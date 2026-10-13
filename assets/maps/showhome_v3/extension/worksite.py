"""The worksite left mid-build: the truck route and where each machine stands, the courtyard paving zones on the
parking deck, a footing half poured in its formwork, and the mud, oil and washout marks. Design frame metres.

Logic of the site: trucks come in from the public street on the gravel haul road (x 447), then either turn west
along the south strip to the brick yard and on up the west lane to the skeleton's delivery bay, or east to the
excavation and the cabins, or onto the deck's east wing to supply the part-done building with bricks. The tyre
ruts (site_tracks.PATHS) follow exactly those lanes; the machines stand where their work stopped.
"""
import json
import math
import random

import common as C
import ext_common as E

# (prop, x, y, z, yaw, lootable)
EQUIPMENT = [
    # Excavation east of the deck: digger on the pit's north lip, dumper waiting, a light tower over the pit.
    ('excavator', 459.6, 762.8, 0, 180, False), ('site_dumper', 468.2, 763.4, 0, 300, False),
    ('light_tower', 451.4, 762.0, 0, 30, False), ('wheelbarrow_tipped', 451.0, 757.0, 0, 40, False),
    # The footing half poured in the west pit: mixer truck with its chute over the formwork, tools dropped.
    ('mixer_truck', 331.0, 844.6, 0, 0, False), ('wheelbarrow', 337.4, 849.2, 0, 160, False),
    ('cement_mixer', 324.4, 846.6, 0, 20, False), ('light_tower', 339.6, 843.0, 0, -40, False),
    # Bricklaying on the part-done building: telehandler at the face, pallets of bricks, mortar and a mixer upstairs.
    ('telehandler', 430.0, 765.2, 0, 270, False), ('brick_pallet', 426.0, 772.0, 0, 0, False),
    ('brick_pallet', 426.0, 786.4, 0, 90, False), ('brick_pallet_used', 427.8, 790.2, 0, 10, False),
    ('brick_pallet', 431.0, 770.6, 0, 5, False), ('site_generator', 431.6, 800.4, 0, 90, False),
    ('cement_mixer', 419.0, 790.0, 6.4, 210, False), ('wheelbarrow', 417.6, 786.6, 6.4, 110, False),
    ('mortar_tub', 421.0, 795.6, 6.4, 0, False), ('mortar_tub', 420.4, 779.0, 6.4, 0, False),
    ('brick_pallet', 419.6, 799.0, 6.4, 0, False), ('brick_pallet_used', 418.8, 782.6, 6.4, 90, False),
    ('light_tower', 434.0, 806.0, 0, 200, False),
    # Skeleton: formwork waiting on the north strip, a generator and debris.
    ('formwork_stack', 381.0, 899.4, 0, 0, False), ('formwork_stack', 414.0, 899.0, 0, 4, False),
    ('debris_pile', 341.8, 872.0, 0, 30, False), ('debris_pile', 392.0, 900.6, 0, 120, False),
    ('site_generator', 455.4, 878.0, 0, 0, False), ('debris_pile', 436.4, 830.0, 0, 70, False),
    ('wheelbarrow_tipped', 342.0, 815.0, 0, 200, False),
    # The cabin yard's outdoor workshop: the rack stands beside the bench, on the deck west of the vehicle ramp (it
    # stood over the ramp's open pit at x 446.6; playtest 2026-10-13). PROPS_CLEAR_OF keeps every grade prop off
    # the deck's openings; the game's full_map_props_at_grade_stand_clear_of_the_deck_openings test checks the same.
    ('workbench', 441.6, 866.2, 0, 0, False), ('garage_shelving', 438.4, 866.25, 0, 0, False),
]


def props_over_openings(instances, catalog, openings):
    """Placed props at grade whose ground parts stand over a hole in the deck: [(instance, volume, opening)].

    A prop's ground parts are its collision volumes reaching within 0.3 m of its base (a crane's jib may pass over
    an opening, its mast may not). openings: [(name, [x0, y0, x1, y1])]; instances below -0.5 m stand on the
    basement floor and are skipped."""
    out, cache = [], {}
    for r in instances:
        x, y, z = r['position']
        row = catalog.get(r['prop_id'])
        if z < -.5 or not row or not row.get('collision'):
            continue
        if r['prop_id'] not in cache:
            path = C.ROOT / 'assets' / row['collision']
            cache[r['prop_id']] = json.loads(path.read_text(encoding='utf8'))['volumes'] if path.exists() else []
        a = math.radians(r.get('yaw_deg', 0))
        c, s = math.cos(a), math.sin(a)
        k = r.get('scale', 1) or 1
        for v in cache[r['prop_id']]:
            pts = [(x + k * (c * p[0] - s * p[1]), y + k * (s * p[0] + c * p[1]), z + k * p[2]) for p in v['vertices']]
            if min(p[2] for p in pts) > z + .3:
                continue
            lo = [min(p[i] for p in pts) for i in (0, 1)]
            hi = [max(p[i] for p in pts) for i in (0, 1)]
            for name, o in openings:
                if min(hi[0], o[2]) - max(lo[0], o[0]) > .05 and min(hi[1], o[3]) - max(lo[1], o[1]) > .05:
                    out.append((r['id'], v['name'], name))
    return out


# Trucks where their deliveries stopped, on the route (moving_truck is a shared prop: placements only).
TRUCKS = [(336.6, 801.2, 180), (334.6, 834.0, 90), (470.2, 806.0, 0), (459.0, 740.6, 90), (470.6, 774.0, 180)]

# Trees planted in the deck's lawn islands between the building rows (residential.tree rows).
DECK_TREES = [('deck_lime_w', 355.5, 821.0, 'broad', 21, .85), ('deck_lime_e', 411.5, 821.0, 'broad', 22, .85),
              ('deck_birch_a', 381.0, 818.0, 'columnar', 23, .8), ('deck_birch_b', 387.6, 824.4, 'columnar', 24, .75),
              ('deck_apple', 390.2, 772.0, 'fruit', 25, .85), ('deck_birch_c', 377.8, 866.0, 'columnar', 26, .8)]

# Ground-blend lanes of the route; the ruts and mud follow these exactly (see site_tracks.PATHS).
LANES = [
    dict(name='south_entry_lane', controls=[(446, 739.6), (400, 739.8), (352, 739.6), (338, 740.4), (336.6, 748)], width_m=5.2, wheel_strength=.62),
    dict(name='west_haul_lane', controls=[(336.6, 748), (336.6, 790), (336.4, 830), (334.0, 840)], width_m=4.6, wheel_strength=.6),
    dict(name='east_entry_lane', controls=[(450.6, 740.4), (462, 740.6), (470.2, 746), (470.2, 800), (469.6, 834)], width_m=5.0, wheel_strength=.6),
    dict(name='deck_supply_lane', controls=[(446.0, 793.0), (436.0, 791.0), (430.0, 780.0), (430.5, 762.0)], width_m=4.6, wheel_strength=.55),
    dict(name='excavation_turnout', controls=[(470.2, 768.0), (464.0, 766.0), (459.0, 769.0)], width_m=4.0, wheel_strength=.5),
    dict(name='material_worker_scuff', controls=[(329, 750), (328, 775), (330, 786)], width_m=1.6, wheel_strength=.18),
]
import material_yards as _MY
LANES += _MY.lanes()
WET_SPOTS = [(337.0, 760.0, 3.0), (336.5, 818.0, 2.6), (470.0, 790.0, 3.2), (444.5, 739.8, 2.4), (430.4, 772.0, 2.2)]

# Deck surface zones (first match wins). The finished building's surroundings are landscaped with real pavers;
# the rest of the deck is still a worksite of poured concrete bays.
DECK_ZONES = [
    ('paver_basket', [371.0, 750.6, 381.0, 759.6]),
    ('parkgrass', [350.0, 812.0, 361.0, 830.0]), ('parkgrass', [406.0, 812.0, 417.0, 830.0]),
    ('parkgrass', [377.6, 814.0, 391.0, 828.0]),
    ('parkgrass', [387.6, 759.6, 392.8, 794.6]), ('parkgrass', [375.4, 846.0, 380.4, 884.0]),
    ('parkgrass', [375.4, 760.0, 379.6, 776.0]),
    ('paver_diamond_worn', [373.6, 836.0, 394.6, 890.0]), ('paver_diamond', [373.6, 750.6, 394.6, 836.0]),
    ('paver_polygon', [345.0, 806.0, 373.6, 836.0]), ('paver_polygon_worn', [394.6, 806.0, 423.0, 836.0]),
    ('paving', [339.3, 744.3, 373.6, 750.6]), ('paving', [339.3, 750.6, 345.0, 806.0]),
]


def half_poured_footing(root, pit):
    """Formwork boxed into the west pit's floor: one half poured and levelled, the other half still a rebar mat."""
    x0, y0, x1, y1 = pit
    inset = 1.5
    a, b, c, d = x0 + inset + .3, y0 + inset + .3, x1 - inset - .3, y1 - inset - .3
    z = -1.4
    ply = E.tm('FootingForm', 'wood_thin', 'ext_wood_weathered', (1.2, .8, .6))
    fresh = E.tm('FootingPour', 'concrete', 'ext_concrete_fresh', (.92, .92, .9))
    steel = C.material('FootingRebar', 'metal_heavy', 'metal_scaffold_tube', (.35, .22, .14), metal=.6)
    for lo, hi in (((a - .03, b - .03, z), (c + .03, b, z + .45)), ((a - .03, d, z), (c + .03, d + .03, z + .45)),
                   ((a - .03, b, z), (a, d, z + .45)), ((c, b, z), (c + .03, d, z + .45))):
        E.box('EXT_FootingForm', lo, hi, ply, root, col='wood_thin')
    mid = (a + c) / 2
    E.box('EXT_FootingPoured', (a, b, z), (mid, d, z + .3), fresh, root, col='concrete')
    for k in range(int((d - b) / .25)):
        y = b + .12 + k * .25
        E.tube('EXT_FootingRebar', (mid, y, z + .12), (c, y, z + .12), .008, steel, root, sides=5)
    for k in range(int((c - mid) / .25)):
        x = mid + .12 + k * .25
        E.tube('EXT_FootingRebar', (x, b, z + .14), (x, d, z + .14), .008, steel, root, sides=5)
    # Spilled concrete down the pit bank where the chute stopped.
    E.box('EXT_FootingSpill', (mid - 1.2, y0 + .4, -.7), (mid + .6, y0 + 1.6, -.6), fresh, root)
    return dict(pit=pit, poured=[a, b, mid, d], rebar_mat=[mid, b, c, d], formwork_height_m=.45)


def basement_dressing(bays):
    """Cars left in their bays (some with the boot open and luggage beside them), cones and barriers round a
    spill, cardboard and debris. (prop, x, y, z, yaw, lootable)."""
    rng = random.Random(61)
    rows = []
    z = -3.2
    chosen = [b for i, b in enumerate(bays) if i % 3 != 1][:14]
    for i, b in enumerate(chosen):
        x, y, _ = b['centre']
        yaw = (0 if b['block'] % 2 == 0 else 180) + rng.uniform(-5, 5)
        if i % 4 == 2:
            rows.append(('car_boot_open', x, y, z, yaw, False))
            back = -1 if b['block'] % 2 == 0 else 1
            rows.append(('suitcase_roller_open', x + rng.uniform(-.5, .5), y + back * 2.9, z, rng.uniform(0, 360), True))
            rows.append(('box_medium_open', x + rng.uniform(.6, 1.0), y + back * 3.3, z, rng.uniform(0, 360), False))
        elif i % 4 != 3:
            rows.append(('city_car', x, y, z, yaw, False))
    for x, y in ((384.0, 820.0), (386.0, 822.2), (382.4, 823.0)):
        rows.append(('traffic_cone', x, y, z, rng.uniform(0, 360), False))
    rows += [('water_barrier', 384.0, 827.0, z, 90, False), ('water_barrier', 384.0, 829.1, z, 92, False),
             ('debris_pile', 352.5, 846.0, z, 40, False), ('debris_pile', 430.0, 760.5, z, 10, False),
             ('box_stack', 340.8, 790.0, z, 0, False), ('box_large', 341.0, 792.0, z, 25, False),
             ('wheelie_bin_lidded_tipped', 433.0, 852.0, z, 60, False), ('wheelbarrow_tipped', 390.0, 864.0, z, 120, False),
             ('backpack', 386.4, 812.0, z, 30, True), ('duffel_bag', 352.0, 836.0, z, 70, True)]
    return rows


def basement_decals():
    rng = random.Random(67)
    spots = []
    for x, y in ((384.0, 830.0), (384.4, 790.0), (370.0, 821.0), (431.0, 790.0), (446.0, 878.0)):
        spots.append((3, x + rng.uniform(-1, 1), y + rng.uniform(-1, 1), rng.uniform(1.4, 2.6), -3.2))
    for x, y in ((447.0, 876.0), (447.6, 882.0), (440.0, 885.0)):
        spots.append((0, x, y, rng.uniform(1.8, 2.8), -3.2))
    return spots


def paver_decals():
    """Stains on the paved zones: oil where vans stood, washout splashes by the unfinished block, mud walked in."""
    return [(3, 386.0, 783.0, 1.2, 0.0), (3, 381.6, 858.0, 1.5, 0.0), (3, 383.6, 807.2, .9, 0.0),
            (2, 396.4, 815.0, 1.8, 0.0), (2, 374.6, 800.4, 1.4, 0.0), (2, 419.8, 812.0, 1.3, 0.0),
            (0, 393.0, 888.0, 1.8, 0.0), (0, 387.8, 846.4, 1.4, 0.0), (0, 434.4, 731.5, 1.6, .012),
            (0, 420.0, 725.6, 1.2, .012), (3, 417.0, 686.8, .8, .012)]


def decal_spots():
    """(atlas cell, x, y, size, z): wet mud along the lanes and at the gates, oil under the trucks and plant,
    concrete washout where the mixers stood, gravel spill at the haul-road mouths."""
    rng = random.Random(53)
    spots = []
    for li, lane in enumerate(LANES):
        pts = lane['controls']
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            length = math.hypot(bx - ax, by - ay)
            t = rng.uniform(2, 6)
            while t < length:
                x, y = ax + (bx - ax) * t / length, ay + (by - ay) * t / length
                side = rng.choice((-1, 1)) * .95
                nx, ny = -(by - ay) / length, (bx - ax) / length
                z = .014 + .003 * li          # on its own lane (site_tracks.lane_z)
                spots.append((0, x + nx * side, y + ny * side, rng.uniform(1.4, 3.2), z))
                t += rng.uniform(5, 11)
    for x, y, yaw in TRUCKS:
        spots.append((3, x + rng.uniform(-.6, .6), y + rng.uniform(-.6, .6), rng.uniform(1.0, 1.8), .014))
    for x, y in ((459.6, 762.4), (430.0, 765.0), (431.6, 800.4), (455.4, 878.0)):
        z = 0.0 if 339 < x < 451 and 744 < y < 896 else .014
        spots.append((3, x, y, 1.4, z))
    for x, y in ((331.0, 847.6), (324.4, 846.6), (426.8, 781.0), (433.0, 771.0)):
        z = 0.0 if 339 < x < 451 and 744 < y < 896 else .014
        spots.append((2, x, y, rng.uniform(1.6, 2.6), z))
    for x, y in ((447.0, 737.0), (447.0, 742.5), (444.0, 793.0), (336.6, 746.0)):
        spots.append((1, x, y, rng.uniform(2.0, 3.0), .014 if y < 744 else 0.0))
    return spots
