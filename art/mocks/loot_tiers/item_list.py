"""The proposed loot list: name | tier | squares (w x h) | stack | value (marks; premium for epic and legendary) | map (empty: any map).
Run it to check the list and write items.json for catalog.html."""
import collections
import json
import pathlib
RAW = """
# Machine parts
Fastener tin|C|1x1|5|40|
Spring set|C|1x1|5|40|
Drive belt|C|2x1|2|55|
Pipe section|C|4x1|1|95|
Bearing set|U|1x1|3|160|
Gear set|U|2x2|1|360|
Hand pump|U|2x3|1|450|
Servo|R|2x1|1|500|
Hydraulic ram|R|4x1|1|1100|
Gearbox|R|3x2|1|1400|
Brushless motor|E|2x1|1|2|
Winch core|L|3x3|1|10|Harbour Front boss
# Electrical
Copper wire|C|1x1|5|45|
Fuse pack|C|1x1|5|40|
Light tube|C|1x3|1|85|
Circuit board|U|1x1|3|240|
Battery pack|U|1x2|1|220|
Cable drum|U|2x2|1|340|
Solar sheet|U|2x3|1|460|Landfall
Sensor head|R|1x1|1|650|
Power inverter|R|2x2|1|1300|
Navigation unit|E|2x2|1|3|
Flight computer|E|3x2|1|4|HULLFALL
Reactor controller|L|2x3|1|7|Hollow Sun
# Tools
Tape roll|C|1x1|5|30|
Hammer|C|1x2|1|60|
Screwdriver set|C|2x1|1|70|
Work lamp|C|1x2|1|80|
Pipe wrench|C|1x3|1|100|
Cordless drill|U|2x2|1|330|
Welding mask|U|2x2|1|280|
Bolt cutter|U|1x4|1|380|
Torque wrench|R|1x3|1|850|
Plasma cutter|R|3x1|1|1200|
Survey laser|E|1x3|1|2|
Calibration kit|E|2x2|1|3|
# Raw stock
Polymer pellets|C|1x1|5|30|
Rubber hose|C|3x1|1|75|
Steel rod|C|1x4|1|85|
Rope coil|C|2x2|1|90|
Sheet offcut|C|2x2|1|100|
Alloy bar|U|2x1|2|260|
Insulation roll|U|2x3|1|400|
Glass pane|U|3x3|1|600|
Lens blank|R|1x1|2|520|
Titanium billet|R|2x2|1|1450|
Superconductor tape|E|1x1|1|2|Plumb Line
Rime crystal|L|1x2|1|6|Rimewell
# Chemicals
Grease tub|C|1x1|3|40|
Paint tin|C|1x1|3|35|
Solvent can|C|1x2|1|50|
Gas bottle|C|1x3|1|100|
Resin tub|U|1x1|3|150|
Coolant cell|U|1x2|1|260|
Chlorine drum|U|2x3|1|480|
Fuel concentrate|R|1x2|1|600|
Catalyst tube|R|1x1|1|800|
Hydrogen tank|R|2x4|1|1800|
Cryo gel|E|2x1|1|2|Rimewell
Reactor salt|E|1x2|1|3|Hollow Sun
# Clinic and lab
Test strips|C|1x1|5|45|
Glove box|C|2x1|1|50|
Saline bag|C|1x2|1|60|
Leg splint|C|1x3|1|65|
Pulse reader|U|1x1|1|190|
Sterile kit|U|2x1|1|250|
Microscope|U|2x2|1|420|
Sample case|R|2x1|1|800|
Scan plate|R|2x3|1|1300|
Centrifuge|R|3x2|1|1500|
Nerve graft|E|1x1|1|3|
Gene library|L|2x2|1|8|Lantern Reef
# Household
Soap bars|C|1x1|5|20|
Enamel mug|C|1x1|3|35|
Table lamp|C|1x2|1|75|
Wool blanket|C|2x2|1|90|
Kettle|C|2x2|1|110|
Wall clock|U|2x2|1|270|
Table radio|U|2x1|1|290|
Rug roll|U|1x4|1|350|
Coffee machine|U|2x3|1|460|
Silver cutlery|R|2x1|1|900|
Record player|R|3x3|1|1700|
Chandelier|E|3x3|1|4|Opaline
# Personal things
Crew tag|C|1x1|5|35|
Playing cards|C|1x1|3|45|
Family print|C|1x1|3|60|
School badge|U|1x1|3|120|Landfall
Pocket slate|U|1x1|1|180|
Wind-up crab|U|1x1|1|240|
Toy tram|U|2x1|1|280|
Charter medal|R|1x1|1|750|
Music box|R|1x1|1|900|
Violin case|R|2x4|1|1900|
Captain's clock|E|1x1|1|3|
Jeweller's tray|E|2x1|1|4|Opaline
# Papers and data
Postcards|C|1x1|5|35|
Old newspaper|C|2x1|1|40|
Cargo manifest|C|1x1|5|70|
Pocket diary|U|1x1|1|160|
Shift ledger|U|1x2|1|230|
Data drive|U|1x1|1|300|
Map tube|U|1x3|1|360|
Survey log|R|1x1|1|600|Rimewell
Sealed ledger|R|1x1|1|750|
Server blade|R|4x1|1|1500|
Cipher disk|E|1x1|1|3|
House charter|L|2x1|1|8|
# Link technology
Ferrite ring|C|1x1|5|40|
Dead relay|C|1x1|3|60|
Signal lamp|C|1x2|1|90|
Signal booster|U|2x1|1|290|
Antenna rod|U|1x4|1|360|
Shield mesh|U|2x2|1|400|
Link capacitor|R|1x1|2|650|
Phase coil|R|1x2|1|950|
Beam lens|R|2x2|1|1500|
Coil fragment|E|1x2|1|2|
Receiver ring|E|2x2|1|3|
Relay heart|L|2x2|1|8|
"""
ITEMS, kind = [], None
for line in RAW.strip().splitlines():
    if line.startswith('#'):
        kind = line[2:]
        continue
    n, t, s, k, v, m = line.split('|')
    w, h = map(int, s.split('x'))
    ITEMS.append(dict(name=n, tier=t, w=w, h=h, stack=int(k), value=int(v), map=m, kind=kind))
RANGE = dict(C=(15, 110), U=(110, 600), R=(500, 1900), E=(1, 4), L=(4, 10))
if __name__ == '__main__':
    assert len({i['name'] for i in ITEMS}) == len(ITEMS)
    for i in ITEMS:
        lo, hi = RANGE[i['tier']]
        assert lo <= i['value'] <= hi, i
        # a big item is worth more in all but less a square than the best small ones: the packing choice
        assert i['w'] * i['h'] <= 9
    print(len(ITEMS), 'items;', dict(collections.Counter(i['tier'] for i in ITEMS)))
    print('per type', dict(collections.Counter(i['kind'] for i in ITEMS)))
    print('shapes', len({(i['w'], i['h']) for i in ITEMS}), collections.Counter(f"{i['w']}x{i['h']}" for i in ITEMS).most_common())
    print('one map only', sum(bool(i['map']) for i in ITEMS))
    for t in 'CUR':
        for big in (0, 1):
            x = [i['value'] * i['stack'] / (i['w'] * i['h']) for i in ITEMS if i['tier'] == t and (i['w'] * i['h'] >= 4) == bool(big)]
            print(t, 'big' if big else 'small', 'marks a square (full stack)', round(sum(x) / len(x)))
    pathlib.Path(__file__).with_name('items.js').write_text('const ITEMS=' + json.dumps(ITEMS) + ';\n', encoding='utf8')
