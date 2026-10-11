"""The basement lived in and left (user feedback 2026-10-11: "the parking is too empty"), dressed with the props
agent's camp kit (batches 14 and 15).

- Abandoned, burned and looted cars in alternate bays (a car with its doors open needs free neighbours), one on
  blocks with its wheels gone, loose doors, wheels, seats, bonnets and glass scattered by them.
- Five squatter camps along walls and between columns: tarp lean-tos, dome tents, cardboard shelters, dirty
  mattresses and sleeping bags, fire barrels, trolleys, laundry lines, rubbish, a camp generator.
- One raider camp, a fight POI in the open foundation of building 3 (x 398.4..413.0, y 852.4..890.6), the one wing
  of the garage open to the sky, so the scrap watchtower (deck at 3.5 m) fits: barricade walls of car doors, sheet
  metal and pallets (full cover; their collision stops bullets), a spiked tyre wall, three ways in (a gate in the
  south wall, a gap in the east wall toward the stair core, a breach in the west wall from the garage), a cooking
  corner, a sleeping corner, a tarped loot stash (L3) with crates, fire barrels and string lights.
Real lights: a warm point light at every fire barrel and along the string lights (fixed, this scene).
"""
import random

import bpy

Z = -3.2
RAIDER = [398.4, 852.4, 413.0, 890.6]
WALL_KINDS = ['barricade_car_doors', 'barricade_sheet_metal', 'barricade_pallet_wall']
WALL_LEN = {'barricade_car_doors': 4.3, 'barricade_sheet_metal': 3.3, 'barricade_pallet_wall': 3.7}


def warm_light(root, at, watts=30, rng_m=6.5, name='CampFire'):
    data = bpy.data.lights.new(name, 'POINT')
    data.energy = watts
    data.color = (1.0, .62, .3)
    data.shadow_soft_size = .3
    data.use_custom_distance = True
    data.cutoff_distance = rng_m
    ob = bpy.data.objects.new('EXT_' + name + 'Light', data)
    bpy.context.scene.collection.objects.link(ob)
    ob.location = at
    ob.parent = root
    ob['part'] = 'parking_basement/camps'
    return ob


def wall_run(a, b, axis, fixed, yaw, gaps, rng, rows):
    """Barricade pieces end to end along x (axis 'x', at y = fixed) or y (axis 'y', at x = fixed) from a to b,
    leaving the gap spans open. Each span is split into equal pieces; each piece is the kind whose length fits it
    best, scaled (0.8-1.25) to fill it exactly, so the wall closes without pieces stacked inside each other."""
    spans = []
    t = a
    for g0, g1 in sorted(gaps) + [(b, b)]:
        if g0 - t > .5:
            spans.append((t, g0))
        t = g1
    n = 0
    for s0, s1 in spans:
        r = s1 - s0
        count = max(1, round(r / 3.8))
        piece = r / count
        for k in range(count):
            fits = [kd for kd in WALL_KINDS if WALL_LEN[kd] * .8 <= piece <= WALL_LEN[kd] * 1.25]
            kind = fits[(n + rng.randrange(len(fits))) % len(fits)] if fits else 'barricade_sheet_metal'
            scale = round(min(1.25, max(.8, piece / WALL_LEN[kind])), 3)
            c = s0 + (k + .5) * piece
            x, y = (c, fixed) if axis == 'x' else (fixed, c)
            rows.append((kind, round(x, 2), round(y, 2), Z, round(yaw + rng.uniform(-2, 2), 1), False, scale))
            n += 1
    return n


def raider_camp(root, rng):
    x0, y0, x1, y1 = RAIDER
    rows = []
    segs = 0
    segs += wall_run(x0, x1, 'x', y0, 0, [(404.0, 407.6)], rng, rows)             # south wall, gate
    segs += wall_run(x0, x1, 'x', y1, 180, [], rng, rows)                          # north wall
    segs += wall_run(y0 + .6, y1 - .6, 'y', x0, 270, [(876.0, 879.4)], rng, rows)  # west wall, breach
    segs += wall_run(y0 + .6, y1 - .6, 'y', x1, 90, [(867.8, 871.2)], rng, rows)   # east wall, gap
    rows += [
        # Lookout in the north-east corner, a generator under it; the stash with its crates in the north-west.
        ('watchtower_scrap', 410.4, 886.6, Z, 200, False), ('generator_camp', 411.4, 880.6, Z, 90, False),
        ('loot_stash_tarped', 401.4, 888.0, Z, 180, True), ('weapon_crate', 403.8, 888.2, Z, 10, True),
        ('ammo_crate', 400.0, 885.4, Z, 80, True), ('ammo_crate', 403.2, 885.8, Z, -15, True),
        # Cooking corner by the west wall.
        ('camp_stove', 400.4, 870.8, Z, 90, False), ('cooking_pot_rack', 401.0, 868.4, Z, 90, False),
        ('crate_table', 403.0, 872.0, Z, 15, False), ('gas_bottle', 399.6, 872.6, Z, 0, False),
        ('cool_box', 403.4, 868.8, Z, 40, True),
        # Sleeping corner in the south-east.
        ('tent_dome', 410.4, 857.0, Z, 0, False), ('tent_dome_collapsed', 410.8, 861.6, Z, 15, False),
        ('mattress_dirty', 406.6, 855.2, Z, 90, False), ('sleeping_bag_pile', 400.8, 855.6, Z, 30, False),
        ('camp_sofa_wrecked', 401.6, 860.4, Z, 75, False),
        # Cover inside: a spiked tyre wall, the car on blocks, a burnt car, barriers, tyres.
        ('spikes_tyre_wall', 405.6, 877.6, Z, 0, False), ('car_on_blocks_kit', 409.4, 868.6, Z, 90, False),
        ('burnt_car', 402.4, 880.4, Z, 12, False), ('concrete_barrier', 407.6, 864.0, Z, 90, False),
        ('tyre_stack', 410.6, 874.4, Z, 20, False),
        ('fire_barrel', 402.6, 866.0, Z, 0, False), ('fire_barrel', 404.4, 858.4, Z, 0, False),
        ('fire_barrel', 407.6, 882.4, Z, 0, False),
        ('string_lights', 407.6, 872.4, Z, 90, False), ('string_lights', 405.8, 858.6, Z, 0, False),
        ('laundry_line_camp', 408.4, 854.0, Z, 0, False), ('bin_bag_heap', 410.8, 854.8, Z, 0, False),
    ]
    lights = 0
    for row in rows:
        pid, x, y, z, yaw = row[:5]
        if pid == 'fire_barrel':
            warm_light(root, (x, y, Z + 1.4), 35, 7.0)
            lights += 1
        elif pid == 'string_lights':
            for d in (-2.0, 2.0):
                at = (x, y + d, Z + 2.3) if abs(yaw - 90) < 1 else (x + d, y, Z + 2.3)
                warm_light(root, at, 12, 4.5, 'CampString')
                lights += 1
    return rows, dict(bounds=RAIDER, barricade_pieces=segs, entries=['south gate x 404.0-407.6', 'east gap y 867.8-871.2',
                      'west breach y 876.0-879.4'], open_to_sky=True, watchtower=[410.4, 886.6, Z + 3.5],
                      stash=[401.4, 888.0, Z], lights=lights)


def squatter_camps(root, rng):
    rows = []
    lights = 0
    camps = []

    def fire(x, y):
        nonlocal lights
        rows.append(('fire_barrel', x, y, Z, 0, False))
        warm_light(root, (x, y, Z + 1.3), 28, 6.0)
        lights += 1
    # 1. West wall strip, y 758..775.
    rows += [('tarp_lean_to', 340.9, 763.0, Z, 90, False), ('mattress_dirty', 341.0, 767.6, Z, 90, False),
             ('sleeping_bag_pile', 342.6, 760.8, Z, 20, False), ('laundry_line_camp', 343.4, 770.6, Z, 90, False),
             ('shopping_trolley', 343.8, 758.4, Z, 30, False), ('bin_bag_heap', 340.8, 773.8, Z, 10, False),
             ('backpack', 341.8, 765.6, Z, 60, True)]
    fire(343.6, 766.0)
    camps.append([339.3, 757.5, 345.0, 775.0])
    # 2. Central gap west of the lane, y 786..799: cardboard shelters between the columns.
    rows += [('cardboard_shelter', 374.6, 789.2, Z, 90, False), ('cardboard_shelter', 377.0, 793.4, Z, 0, False),
             ('mattress_dirty', 377.4, 787.8, Z, 0, False), ('shopping_trolley_tipped', 373.6, 795.6, Z, 160, False),
             ('flytip_pile', 372.8, 798.4, Z, 30, False), ('duffel_bag', 376.0, 786.6, Z, 20, True)]
    fire(378.6, 790.8)
    camps.append([372.0, 786.0, 379.6, 799.0])
    # 3. Cross zone north-west, y 826..837: two tents, laundry, a stove on a crate table.
    rows += [('tent_dome', 349.6, 829.6, Z, 0, False), ('tent_dome_collapsed', 358.0, 834.4, Z, 90, False),
             ('laundry_line_camp', 353.75, 828.4, Z, 90, False), ('crate_table', 350.6, 834.0, Z, 10, False),
             ('camp_stove', 350.6, 834.0, Z + 1.0, 20, False), ('gas_bottle', 348.8, 835.4, Z, 0, False),
             ('cool_box', 352.6, 826.8, Z, 70, True), ('shopping_trolley_tipped', 356.2, 828.2, Z, 30, False),
             ('bin_bag_heap', 346.4, 835.8, Z, 0, False)]
    fire(352.2, 831.8)
    camps.append([346.0, 826.0, 362.0, 837.0])
    # 4. North-east, the east wing by the north wall.
    rows += [('tarp_lean_to', 426.4, 894.0, Z, 0, False), ('mattress_dirty', 426.2, 893.4, Z, 0, False),
             ('shopping_trolley', 423.4, 890.4, Z, 200, False), ('flytip_pile', 431.4, 894.0, Z, 180, False)]
    fire(429.8, 891.2)
    camps.append([423.0, 889.5, 432.0, 895.7])
    # 5. East wing south of the ramp, against the east wall: the biggest settlement.
    rows += [('tarp_lean_to', 449.0, 760.6, Z, 270, False), ('tarp_lean_to', 449.0, 772.4, Z, 270, False),
             ('tent_dome', 444.4, 757.0, Z, 30, False), ('tent_dome', 441.8, 782.6, Z, 100, False),
             ('cardboard_shelter', 448.8, 788.4, Z, 90, False), ('laundry_line_camp', 445.0, 766.6, Z, 0, False),
             ('camp_sofa_wrecked', 442.8, 772.2, Z, 270, False), ('sleeping_bag_pile', 448.4, 765.4, Z, 0, False),
             ('mattress_dirty', 448.6, 776.6, Z, 90, False), ('shopping_trolley', 441.0, 764.8, Z, 80, False),
             ('shopping_trolley_tipped', 446.4, 792.8, Z, 10, False), ('generator_camp', 449.4, 783.0, Z, 90, False),
             ('bin_bag_heap', 447.6, 753.6, Z, 40, False), ('crate_table', 441.8, 777.2, Z, 0, False)]
    fire(444.6, 769.8)
    fire(445.4, 786.6)
    camps.append([440.0, 752.0, 450.4, 795.0])
    return rows, dict(camps=camps, lights=lights)


def cars(bays, rng):
    """Cars in alternate bays (mixed colours, some burnt or looted with doors open), one on blocks, parts by them."""
    kinds = ['burnt_car', 'sedan_car_graphite', 'suv_car_open', 'city_car_open', 'car_on_blocks_kit', 'estate_car_open',
             'pickup_truck_slate', 'suv_car_red', 'car_boot_open', 'sedan_car_sage', 'suv_car_cream', 'burnt_car',
             'pickup_truck_cream', 'sedan_car', 'suv_car_slate', 'city_car_open_b']
    parts = ['car_door_loose', 'car_wheel_loose', 'car_seat_loose', 'broken_glass_scatter', 'car_bonnet_loose']
    rows = []
    # Block 3's bays lie in the open foundation, now the raider camp.
    chosen = [b for b in bays if b['slot'] % 2 == (b['block'] % 2) and b['block'] != 3][:16]
    for i, b in enumerate(chosen):
        x, y, _ = b['centre']
        kind = kinds[i % len(kinds)]
        yaw = (0 if b['block'] % 2 == 0 else 180) + rng.uniform(-6, 6)
        rows.append((kind, x, y, Z, yaw, kind in ('car_boot_open', 'estate_car_open')))
        back = -1 if b['block'] % 2 == 0 else 1
        if kind == 'car_boot_open':
            rows.append(('suitcase_roller_open', x + rng.uniform(-.5, .5), y + back * 2.9, Z, rng.uniform(0, 360), True))
        elif i % 3 == 0 or kind in ('car_on_blocks_kit', 'burnt_car'):
            rows.append((parts[i % len(parts)], x + rng.uniform(-.4, .4), y + back * 3.1, Z, rng.uniform(0, 360), False))
    rows += [('burnt_car', 366.0, 812.4, Z, 32, False), ('panel_van_clay', 404.0, 831.0, Z, -18, False),
             ('suv_car_open', 392.6, 760.0, Z, 172, False), ('car_wheel_loose', 368.6, 815.0, Z, 40, False),
             ('broken_glass_scatter', 365.0, 809.4, Z, 0, False)]
    return rows


def build(root, bays):
    rng = random.Random(29)
    raider_rows, raider = raider_camp(root, rng)
    squat_rows, squat = squatter_camps(root, rng)
    car_rows = cars(bays, rng)
    rows = raider_rows + squat_rows + car_rows
    rows += [('traffic_cone', 384.0, 820.0, Z, 0, False), ('traffic_cone', 386.0, 822.2, Z, 40, False),
             ('water_barrier', 384.0, 827.0, Z, 90, False), ('wheelbarrow_tipped', 390.0, 864.0, Z, 120, False),
             ('wheelie_bin_lidded_tipped', 433.0, 852.0, Z, 60, False), ('debris_pile', 352.5, 846.0, Z, 40, False)]
    return rows, dict(raider_camp=raider, squatter_camps=squat, cars=len(car_rows), kit='props batches 14 and 15')
