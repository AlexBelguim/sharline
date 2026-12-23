"""The proposed roll, tried on Harbour Front's own loot spots: tier first (top down), then type, then item.
A place raises the chance of each hit (x) and can give more tries; some boxes guarantee a slot. No hard caps."""
import collections, contextlib, io, random, re, statistics
with contextlib.redirect_stdout(io.StringIO()):
    src = open(__file__.replace('tier_rolls', 'count_today'), encoding='utf8').read().split('N=3000')[0]
exec(src)
from item_list import ITEMS
BASE = [('Legendary', .001), ('Epic', .012), ('Rare', .09), ('Uncommon', .34)]      # a plain slot, one try each
GOOD = [('Legendary', .004), ('Epic', .05), ('Rare', .20), ('Uncommon', .45)]        # a good slot
PLACE = {1: (.5, 1), 2: (1, 1), 3: (1.6, 1), 4: (2, 3)}                             # danger: (chance x, tries)
FLOOR = {'secure_safe': 'Rare', 'drop_cache': 'Rare', 'weapon_case': 'Uncommon', 'customs_crate': 'Uncommon'}
ORDER = ['Common', 'Uncommon', 'Rare', 'Epic', 'Legendary']
D1 = ('sub', 'car_park', 'lockers', 'chandler', 'shelter', 'canteen', 'cafe', 'home', 'trailer', 'booth', 'gate_n', 'canopy')
D3 = ('master', 'records', 'cage', 'dock', 'engine', 'hold', 'bridge', 'cabin', 'accom', 'corridor', 'cold_sample', 'cold_desk', 'cold_rack', 'well', 'walk', 'bow', 'court')
def danger(i):
    s = i.removeprefix('hf_').removeprefix('mat_')
    return 4 if s.startswith('zero') else 1 if s.startswith(D1) else 3 if s.startswith(D3) else 2
def tier(slot, d):
    x, tries = PLACE[d]
    for t, p in (GOOD if 'good' in slot or slot in ('secure', 'salvage_l4') else BASE):
        k = x if t != 'Uncommon' else min(x, 1.3)
        if any(random.random() < min(p * k, .9) for _ in range(tries)): return t
    return 'Common'
def new_raid():
    act, g, out = [], collections.defaultdict(list), []
    for s in M['loot_spots']:
        if s.get('group'): g[s['group']].append(s)
        elif random.random() < s.get('spawn_chance', 1): act.append((s, 0))
    for k in M['loot_groups']:
        m = g[k['id']][:]
        for _ in range(min(len(m), random.randint(int(k['min']), int(k['max'])))):
            x = random.choices(m, [q.get('spawn_chance', 1) for q in m])[0]; m.remove(x); act.append((x, 1))
    for s, gr in act:
        t = s['loot_table']
        if s.get('choices'):
            c = dict(s['choices'])
            if gr: c.pop('none', None)
            t = wk(c)
            if t == 'none': continue
        b = B['boxes'][t]; lo, hi = s.get('count') or b['pulls']; k = random.randint(int(lo), int(hi))
        bag = [n for n, q in b['bag'] for _ in range(int(q))]; random.shuffle(bag)
        d = danger(s['id']); got = [tier(n, d) for n in (bag * 3)[:k]]
        f = FLOOR.get(t)
        if f and max(map(ORDER.index, got)) < ORDER.index(f): got[0] = f
        out += [(d, s['id'], x) for x in got]
    return out
if __name__ == '__main__':
    random.seed(7); N = 4000; raids = [new_raid() for _ in range(N)]
    print('a raid, whole map:', {t: round(sum(x[2] == t for r in raids for x in r) / N, 1) for t in ORDER}, 'all', round(sum(map(len, raids)) / N))
    top = sorted(sum(x[2] in ('Epic', 'Legendary') for x in r) for r in raids)
    print('epic + legendary a raid: mean', round(statistics.mean(top), 1), 'lucky and unlucky 1 in 10:', top[N // 10], top[N * 9 // 10], 'most', top[-1], 'none', top.count(0) / N)
    for d in PLACE:
        c = collections.Counter(x[2] for r in raids for x in r if x[0] == d); n = sum(c.values())
        print('danger', d, 'items', round(n / N), {t: round(100 * c[t] / n, 1) for t in ORDER})
    # adding items must not move the tiers: the tier roll never reads the list; show what a list twice as long does to one item
    pool = collections.Counter(i['tier'] for i in ITEMS if not i['map'])
    print('items a tier in the shared pool', dict(pool))
    for share in (1 / 3,):
        for size, items in (('26 items', 26), ('all shared', None)):
            byt = {t: [i['name'] for i in ITEMS if i['tier'] == t[0] and (not i['map'])] for t in ORDER}
            if items: byt = {t: v[:max(1, round(items * len(v) / sum(pool.values())))] for t, v in byt.items()}
            seen = []
            for r in raids[:1500]:
                mine = [x[2] for x in r if random.random() < share and random.random() < .5]   # half the slots stay guns and gear
                seen.append((len(mine), len({random.choice(byt[t]) for t in mine})))
            print(size, 'loot picked up', round(statistics.mean(a for a, _ in seen)), 'different ones', round(statistics.mean(b for _, b in seen)))
