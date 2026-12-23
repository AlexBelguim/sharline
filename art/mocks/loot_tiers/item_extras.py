"""Proposal: weight, carry kind and scrap results for the 120 items of item_list.py. Run it to check the rules and print
the numbers the plan quotes; writes 05_weight_and_scrap.md (one table row an item).
  raid result  = a third of the base's basic materials, scrap and machine parts only, counted over the whole stack
  base result  = basic materials, or the item's own special result"""
import pathlib
import random
import statistics
import tier_rolls  # noqa: F401  (same folder: the simulation the counts come from)
from item_list import ITEMS
KG = {
    'Machine parts': [.4, .4, .5, 3, 1.2, 4, 6, 1.5, 7, 12, 2, 30],
    'Electrical': [.5, .2, .5, .3, 2, 5, 4, .6, 6, 4, 5, 8],
    'Tools': [.2, 1, .8, .7, 2, 2, 1.5, 4, 3, 5, 2, 3],
    'Raw stock': [.5, 1.5, 4, 3, 5, 3, 3, 12, .3, 9, .3, 2],
    'Chemicals': [.6, 1, 1.5, 4, 1, 2, 10, 3, .8, 16, 1.5, 2],
    'Clinic and lab': [.1, .4, 1, .7, .3, 1, 4, 1.5, 3, 9, .2, 2],
    'Household': [.2, .3, 1.5, 1.5, 1.2, 1, 1.8, 5, 6, 1.5, 8, 14],
    'Personal things': [.05, .1, .1, .1, .4, .3, .8, .2, .6, 3, .3, 1],
    'Papers and data': [.05, .1, .1, .2, .5, .2, .4, .3, .8, 4, .1, .8],
    'Link technology': [.2, .4, .8, 1.2, 2, 4, 1, 1.5, 4, 2, 4, 6],
}
CLOTH = {'Rime crystal', 'Reactor salt', 'Nerve graft', 'Relay heart'}
DATA = {'Winch core', 'Hydrogen tank', 'Chandelier', 'Glass pane'}
SHARE = {k: .5 for k in KG} | {'Clinic and lab': .2, 'Household': .2, 'Personal things': .2, 'Papers and data': 0}
SCRAP, PART, CORE = 15, 110, 700  # what they sell for
EPIC = {'E': 900, 'L': 1800}      # basic materials the base gets from an epic or a legendary, in marks
SPECIAL = {
    'Servo': {'Copper wire': 2, 'Bearing set': 1}, 'Gearbox': {'Gear set': 1, 'Bearing set': 2},
    'Brushless motor': {'Servo': 1, 'Copper wire': 4}, 'Winch core': {'Control core': 2, 'Gearbox': 1},
    'Navigation unit': {'Control core': 1, 'Circuit board': 2}, 'Flight computer': {'Control core': 1, 'Circuit board': 4},
    'Reactor controller': {'Control core': 3}, 'Cordless drill': {'Battery pack': 1},
    'Plasma cutter': {'Circuit board': 1, 'Battery pack': 1}, 'Microscope': {'Circuit board': 1},
    'Centrifuge': {'Servo': 1, 'Circuit board': 1}, 'Coffee machine': {'Copper wire': 3},
    'Record player': {'Servo': 1}, 'Server blade': {'Circuit board': 2, 'Data drive': 1},
    'Coil fragment': {'Phase coil': 1}, 'Relay heart': {'Beam coil': 1, 'Phase coil': 2},
}
by = {i['name']: i for i in ITEMS}
price = {i['name']: i['value'] for i in ITEMS if i['tier'] in 'CUR'} | {'Control core': CORE}


def basic(marks, parts):
    """Marks of basic materials as (scrap, machine parts)."""
    p = int(marks * .6 / PART) if parts else 0
    return int((marks - p * PART) / SCRAP), p


seen = {}
for i in ITEMS:
    seen[i['kind']] = seen.get(i['kind'], -1) + 1
    i['kg'] = KG[i['kind']][seen[i['kind']]]
    i['carry'] = 'cloth' if i['name'] in CLOTH else 'data' if i['name'] in DATA else 'any'
    worth = EPIC.get(i['tier'], i['value']) * (SHARE[i['kind']] if i['tier'] in 'CUR' else min(1, 2 * SHARE[i['kind']]))
    full = worth * i['stack']
    i['base'] = basic(full, i['tier'] != 'C')
    i['raid'] = basic(full / 3, i['tier'] != 'C')
    v = lambda r: r[0] * SCRAP + r[1] * PART
    if i['tier'] in 'CUR':
        assert v(i['raid']) <= v(i['base']) / 2.4 + SCRAP and v(i['base']) <= i['value'] * i['stack'] * .5, i
    i['seconds'] = 2 + i['w'] * i['h']
    s = SPECIAL.get(i['name'])
    if s and i['tier'] in 'CUR':
        assert sum(price[n] * c for n, c in s.items()) < i['value'], ('recycling beats selling', i['name'])


def txt(r):
    return ', '.join(x for x in (f'{r[0]} scrap' if r[0] else '', f"{r[1]} machine part{'s' * (r[1] > 1)}" if r[1] else '') if x) or 'nothing'


def slow(kg, limit, per10):
    return max(.5, 1 - max(0, kg - limit) / limit * 10 * per10)


if __name__ == '__main__':
    T = dict(C='Common', U='Uncommon', R='Rare', E='Epic', L='Legendary')
    rows = ['| Item | Tier | Weight of one, kg | Pack | Scrapped in a raid (full stack) | Recycled at the base (full stack) |', '|---|---|---|---|---|---|']
    for i in ITEMS:
        s = SPECIAL.get(i['name'])
        b = 'Special: ' + ', '.join(f'{c} {n.lower()}' for n, c in s.items()) if s else txt(i['base'])
        rows.append(f"| {i['name']} | {T[i['tier']]} | {i['kg']:g} | {dict(any='Any', cloth='Cloth only', data='Data only')[i['carry']]} | {txt(i['raid'])} | {b} |")
    pathlib.Path(__file__).with_name('05_weight_and_scrap.md').write_text('# Every item: weight, pack and scrap\n\nThe scrap columns are for a full stack. The rules are in the loot plan.\n\n' + '\n'.join(rows), encoding='utf8')
    assert len(ITEMS) == 120
    odds = dict(C=50, U=33, R=14, E=2.6, L=.4)
    n = {t: sum(i['tier'] == t for i in ITEMS) for t in odds}
    rnd = random.Random(1)
    for cells in (20, 30, 42):  # daypack, field pack, hauler
        loads = []
        for _ in range(4000):
            left, kg = cells, 0
            for _ in range(200):
                i = rnd.choices(ITEMS, [odds[x['tier']] / n[x['tier']] for x in ITEMS])[0]
                c = rnd.randint(1, i['stack'])
                if i['w'] * i['h'] <= left:
                    left -= i['w'] * i['h']; kg += i['kg'] * c
                if not left: break
            loads.append(kg)
        loads.sort()
        print(cells, 'squares of loot: middle', round(statistics.median(loads)), 'kg, heavy tenth', round(loads[3600]))
    for kg in (40, 44, 50, 60, 80, 100, 120):
        print(kg, 'kg: standard', round(slow(kg, 40, .04) * 100), 'workframe', round(.95 * slow(kg, 80, .02) * 100))
    print('special', len(SPECIAL), 'raid gives nothing', sum(i['raid'] == (0, 0) for i in ITEMS))
