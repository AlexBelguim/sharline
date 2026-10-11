"""The basement lived in and left (user feedback 2026-10-11: "the parking is too empty").

- Abandoned, burned and looted cars in the bays and a few dumped across the open zones.
- Four small squatter camps along walls and between columns: tarp lean-tos, a ridge tent, cardboard shelters,
  mattresses and sleeping bags, burning drums, trolleys, laundry lines, rubbish.
- One raider camp, a fight POI in the east wing south of the ramp (x 438.6..450.4, y 751.5..800.5): barricade walls
  of pallets, sheet metal and car doors (solid collision, they stop bullets), a gate gap on the aisle, a gap from the
  south strip and a collapsed breach to the north; inside a low scrap lookout platform, burning drums, string lights,
  a tarped stash of loot crates, a cooking corner and a sleeping corner, cover pieces between them.

The camp kit (tents, lean-tos, barricade panels, lookout, stash) is the props agent's batch 14; until it lands these
are stand-ins built here or existing catalog props, kept in one place (CAMP_SWAPS) so the swap is a placement change.
The basement ceiling is 2.95 m (2.5 m under the beams): the lookout platform stands 0.9 m high, between beam rows.
"""
import math
import random

import bpy

import common as C
import ext_common as E
import basement_structure as BS

Z = -3.2
# Catalog ids that replace the stand-ins once batch 14 is on main (stand-in name -> intended kit prop).
CAMP_SWAPS = {'BarricadeSegment': 'barricade_* (car doors, sheet, pallets)', 'ScrapLookout': 'scrap watchtower',
              'TarpLeanTo': 'tarp lean-to', 'RidgeTent': 'tent', 'CardboardShelter': 'cardboard shelter',
              'tarped_stack': 'tarped loot stash'}
RAIDER = [438.6, 751.5, 450.4, 800.5]


def mats():
    return dict(
        pallet=C.material('CampPallet', 'wood_thin', 'timber_pallets'),
        rust=E.plain('CampSheetRust', 'sheet_metal', (.11, .05, .03), .7, .3),
        galv=E.plain('CampSheetGalv', 'sheet_metal', (.32, .33, .33), .55, .5),
        green=E.plain('CampSheetGreen', 'sheet_metal', (.06, .12, .08), .6, .3),
        doors=[E.plain('CarDoor' + n, 'sheet_metal', c, .35, .4) for n, c in
               (('Slate', (.09, .11, .13)), ('Red', (.32, .04, .03)), ('Cream', (.55, .5, .4)), ('Sage', (.14, .2, .14)))],
        glass=E.plain('CarDoorGlass', 'glass', (.04, .05, .055), .1),
        tarp=E.tm('CampTarpBlue', 'fabric', 'ext_tarp_blue'),
        canvas=E.plain('CampTentGreen', 'fabric', (.07, .12, .06), .85),
        orange=E.plain('CampTentOrange', 'fabric', (.45, .13, .03), .85),
        card=E.plain('Cardboard', 'wood_thin', (.3, .2, .11), .9),
        bag=[E.plain('SleepingBag' + n, 'fabric', c, .85) for n, c in
             (('Navy', (.03, .05, .12)), ('Olive', (.1, .12, .05)), ('Maroon', (.18, .03, .04)))],
        cloth=[E.plain('LaundryCloth' + n, 'fabric', c, .9) for n, c in
               (('White', (.5, .48, .44)), ('Blue', (.06, .1, .22)), ('Ochre', (.4, .26, .06)))],
        pole=C.material('CampPole', 'sheet_metal', None, (.35, .36, .36), rough=.5, metal=.6),
        wire=E.plain('CampWire', 'plastic', (.02, .02, .02), .6),
        bulb=BS.emissive('StringBulb', (1.0, .78, .45), 8.0),
        bulb_dead=E.plain('StringBulbDead', 'glass', (.25, .22, .18), .3),
        scaffold=C.material('CampScaffold', 'sheet_metal', 'metal_scaffold_tube', (.9, .93, .95), metal=.8),
        ply=E.tm('CampPly', 'wood_thin', 'ext_wood_weathered', (1.2, .8, .6)),
    )


def warm_light(root, at, watts=30, rng_m=6.0, name='CampFire'):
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


# ------------------------------------------------------------------------------------------------ stand-ins
def barricade_segment(root, M, a, b, rng, height=2.0):
    """One 2-2.6 m wall piece between points a and b (on the floor): pallets on edge below, sheets or car doors above,
    every piece slightly off true. One solid collision slab (bullets stop)."""
    ax, ay = a
    bx, by = b
    length = math.hypot(bx - ax, by - ay)
    yaw = math.degrees(math.atan2(by - ay, bx - ax))
    cx, cy = (ax + bx) / 2, (ay + by) / 2
    ux, uy = (bx - ax) / length, (by - ay) / length
    n = max(1, round(length / 1.2))
    for k in range(n):
        t = (k + .5) / n
        px, py = ax + (bx - ax) * t, ay + (by - ay) * t
        E.oriented_box('EXT_CampBarricadePallet', (px, py, Z + .6), (length / n - .04, .14, 1.2), yaw + rng.uniform(-3, 3),
                       M['pallet'], root, roll_deg=rng.uniform(-3, 3))
    k = 0
    t = .0
    while t < length - .3:
        w = rng.uniform(.9, 1.25)
        w = min(w, length - t)
        px, py = ax + ux * (t + w / 2), ay + uy * (t + w / 2)
        kind = rng.random()
        off = rng.uniform(-.03, .05)
        if kind < .3:
            door = rng.choice(M['doors'])
            E.oriented_box('EXT_CampCarDoor', (px - uy * off, py + ux * off, Z + 1.62), (w, .08, .86), yaw + rng.uniform(-4, 4), door,
                           root, roll_deg=rng.uniform(-4, 4))
            E.oriented_box('EXT_CampCarDoorGlass', (px - uy * (off + .045), py + ux * (off + .045), Z + 1.86), (w * .7, .01, .32),
                           yaw, M['glass'], root)
        else:
            mat = M['rust'] if kind < .7 else (M['galv'] if kind < .9 else M['green'])
            E.oriented_box('EXT_CampSheet', (px - uy * off, py + ux * off, Z + 1.55 + rng.uniform(-.05, .1)),
                           (w + .1, .025, rng.uniform(.8, 1.05)), yaw + rng.uniform(-6, 6), mat, root,
                           roll_deg=rng.uniform(-5, 5), pitch_deg=rng.uniform(-3, 3))
        t += w - .05
        k += 1
    E.col_oriented('EXT_CampBarricadeCol', (cx, cy, Z + height / 2), (length, .3, height), yaw, 'sheet_metal', root,
                   walkable=False)


def lean_to(root, M, x0, y0, x1, y1, wall_side, rng):
    """Blue tarp lean-to against a wall: from 1.8 m on the wall down to the floor 1.7 m out, two poles, a ground sheet.
    wall_side: 'w', 'e', 's' or 'n' (where the wall is)."""
    h = 1.8
    if wall_side in ('w', 'e'):
        xw = x0 if wall_side == 'w' else x1
        xo = xw + (1.7 if wall_side == 'w' else -1.7)
        top = [(xw, y0, Z + h), (xw, y1, Z + h)]
        low = [(xo, y0, Z + .25), (xo, y1, Z + .25)]
    else:
        yw = y0 if wall_side == 's' else y1
        yo = yw + (1.7 if wall_side == 's' else -1.7)
        top = [(x0, yw, Z + h), (x1, yw, Z + h)]
        low = [(x0, yo, Z + .25), (x1, yo, Z + .25)]
    verts = top + low[::-1]
    # Both faces drawn: a second copy of the sheet, wound the other way.
    ob = E.mesh('EXT_CampTarpLeanTo', verts + verts, [(0, 1, 2, 3), (7, 6, 5, 4)], M['tarp'], root, repeat=1.5)
    ob['part'] = 'parking_basement/camps'
    for p in low:
        E.tube('EXT_CampPole', (p[0], p[1], Z), (p[0], p[1], Z + .32), .02, M['pole'], root, sides=6)
    pts = [(v[0], v[1], v[2] + d) for v in verts for d in (0, .03)]
    E.hull_collision('EXT_CampTarpLeanToCol', pts, 'fabric', root, walkable=False)


def ridge_tent(root, M, x, y, yaw, mat):
    """2.2 x 1.6 m ridge tent, 1.15 m high, door end open (dark)."""
    L, W, H = 2.2, 1.6, 1.15
    a = math.radians(yaw)
    c, s = math.cos(a), math.sin(a)

    def P(lx, ly, lz):
        return (x + c * lx - s * ly, y + s * lx + c * ly, Z + lz)
    v = [P(-L / 2, -W / 2, 0), P(L / 2, -W / 2, 0), P(L / 2, 0, H), P(-L / 2, 0, H), P(L / 2, W / 2, 0), P(-L / 2, W / 2, 0)]
    faces = [(0, 1, 2, 3), (3, 2, 4, 5), (1, 4, 2), (5, 0, 3), (9, 8, 7, 6), (11, 10, 8, 9)]
    ob = E.mesh('EXT_CampRidgeTent', v + v, faces, mat, root, repeat=1.0)
    ob['part'] = 'parking_basement/camps'
    E.hull_collision('EXT_CampRidgeTentCol', v, 'fabric', root, walkable=False)


def cardboard_shelter(root, M, x, y, yaw, rng):
    a = math.radians(yaw)
    for k in range(3):
        lx = -.9 + k * .9
        E.oriented_box('EXT_CampCardboard', (x + math.cos(a) * lx, y + math.sin(a) * lx, Z + .45), (.85, 1.0, .9),
                       yaw + rng.uniform(-6, 6), M['card'], root, col='wood_thin')
    E.oriented_box('EXT_CampCardboardRoof', (x, y, Z + .93), (2.9, 1.3, .02), yaw + 2, M['card'], root, roll_deg=rng.uniform(-4, 4))


def bedding(root, M, x, y, yaw, rng):
    E.oriented_box('EXT_CampSleepingBag', (x, y, Z + .32), (.75, 1.95, .14), yaw, rng.choice(M['bag']), root)


def laundry(root, M, a, b, rng):
    E.tube('EXT_CampLaundryLine', (a[0], a[1], Z + 1.75), (b[0], b[1], Z + 1.75), .004, M['wire'], root, sides=4)
    n = int(math.hypot(b[0] - a[0], b[1] - a[1]) / .6)
    for k in range(1, n):
        if rng.random() < .35:
            continue
        t = k / n
        px, py = a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
        yaw = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
        E.oriented_box('EXT_CampLaundry', (px, py, Z + 1.75 - .3), (.42, .01, .6), yaw, rng.choice(M['cloth']), root)


def string_lights(root, M, pts, rng, lights_every=3):
    """Bulbs on a sagging wire through the points (ceiling height), a real light on every few bulbs."""
    n_lights = 0
    for (ax, ay), (bx, by) in zip(pts, pts[1:]):
        length = math.hypot(bx - ax, by - ay)
        steps = max(2, int(length / .6))
        prev = None
        for k in range(steps + 1):
            t = k / steps
            x, y = ax + (bx - ax) * t, ay + (by - ay) * t
            z = -.75 - .35 * math.sin(math.pi * t)
            if prev:
                E.tube('EXT_CampStringWire', prev, (x, y, z), .004, M['wire'], root, sides=4)
            prev = (x, y, z)
            if 0 < k < steps:
                working = rng.random() < .8
                E.box('EXT_CampStringBulb', (x - .03, y - .03, z - .09), (x + .03, y + .03, z - .02),
                      M['bulb'] if working else M['bulb_dead'], root)
                if working and k % lights_every == 0:
                    warm_light(root, (x, y, z - .12), 12, 4.5, 'CampString')
                    n_lights += 1
    return n_lights


def lookout(root, M, x, y):
    """Scrap lookout platform: 2.4 m square deck 0.9 m up on scaffold legs, sheet-metal parapet to 1.9 m with firing
    gaps, pallet steps on the south side."""
    hx = 1.2
    for dx in (-hx + .1, hx - .1):
        for dy in (-hx + .1, hx - .1):
            E.tube('EXT_LookoutLeg', (x + dx, y + dy, Z), (x + dx, y + dy, Z + .9), .03, M['scaffold'], root, sides=8)
    E.box('EXT_LookoutDeck', (x - hx, y - hx, Z + .82), (x + hx, y + hx, Z + .9), M['ply'], root, col='wood_thick')
    E.box('EXT_LookoutDeckSupport', (x - hx + .1, y - hx + .1, Z), (x + hx - .1, y + hx - .1, Z + .82), M['ply'], root,
          col='wood_thick')
    for side in range(4):
        a = side * 90
        for k in range(3):
            if side == 0 and k == 1:
                continue                          # the gap the steps arrive at
            off = -.8 + k * .8
            if side in (0, 2):
                cx, cy = x + off, y + (-hx if side == 0 else hx)
                size = (.7, .04, .62)
            else:
                cx, cy = x + (-hx if side == 3 else hx), y + off
                size = (.04, .7, .62)
            mat = M['rust'] if (side + k) % 2 else M['galv']
            E.box('EXT_LookoutParapet', (cx - size[0] / 2, cy - size[1] / 2, Z + .9), (cx + size[0] / 2, cy + size[1] / 2, Z + .9 + size[2]),
                  mat, root, col='sheet_metal', walkable=False)
    for k, h in enumerate((.3, .6)):
        E.box('EXT_LookoutStep', (x - .45, y - hx - .45 * (2 - k), Z), (x + .45, y - hx - .45 * (1 - k), Z + h), M['pallet'], root,
              col='wood_thick')


# ------------------------------------------------------------------------------------------------ layouts
def raider_camp(root, M, rng):
    x0, y0, x1, y1 = RAIDER
    segs = []
    # West wall facing the aisle (gate gap y 773.5..776.5), south wall (gap x 444..446), north wall (breach x 447..449.5).
    for a, b in ((752.0, 773.5), (776.5, 800.0)):
        y = a
        while y < b - .3:
            yb = min(b, y + rng.uniform(2.0, 2.6))
            segs.append(((x0, y), (x0 + rng.uniform(-.08, .08), yb)))
            y = yb
    for a, b in ((x0, 444.0), (446.0, x1)):
        x = a
        while x < b - .3:
            xb = min(b, x + rng.uniform(2.0, 2.6))
            segs.append(((x, y0), (xb, y0 + rng.uniform(-.08, .08))))
            x = xb
    for a, b in ((x0, 447.0), (449.5, x1)):
        x = a
        while x < b - .3:
            xb = min(b, x + rng.uniform(2.0, 2.6))
            segs.append(((x, y1), (xb, y1 + rng.uniform(-.08, .08))))
            x = xb
    for a, b in segs:
        barricade_segment(root, M, a, b, rng)
    lookout(root, M, 444.5 - 2.6, 790.6)
    lights = 0
    for x, y in ((441.2, 760.5), (447.6, 781.5), (441.6, 795.8)):
        warm_light(root, (x, y, Z + 1.3), 30, 6.5)
        lights += 1
    lights += string_lights(root, M, [(439.2, 752.4), (444.0, 764.0), (449.6, 772.0), (444.2, 786.0), (439.4, 799.6)], rng)
    lean_to(root, M, 447.4, 758.0, 450.4, 770.0, 'e', rng)
    for k in range(3):
        bedding(root, M, 449.1, 760.0 + k * 3.4, rng.uniform(-6, 6), rng)
    lean_to(root, M, 446.0, 795.5, 450.4, 800.4, 'n', rng)
    rows = [
        # Cover and dressing inside the walls.
        ('burn_drum', 441.2, 760.5, Z, 0, False), ('burn_drum', 447.6, 781.5, Z, 0, False),
        ('burn_drum', 441.6, 795.8, Z, 0, False), ('tyre_stack', 442.4, 769.0, Z, 20, False),
        ('tyre_stack', 446.4, 788.6, Z, 75, False), ('concrete_barrier', 441.2, 778.6, Z, 90, False),
        ('burnt_car', 446.6, 776.0, Z, 8, False), ('metal_crate', 443.0, 783.2, Z, 30, False),
        ('water_barrier', 444.2, 754.6, Z, 0, False),
        # Sleeping corner.
        ('mattress', 449.0, 760.2, Z, 4, False), ('mattress', 449.1, 763.6, Z, -3, False), ('mattress', 449.0, 767.0, Z, 2, False),
        ('sofa', 446.2, 764.4, Z, 90, False), ('bin_bag_heap', 447.6, 753.6, Z, 40, False),
        # Cooking corner.
        ('gas_bottle', 442.6, 792.6, Z, 0, False), ('gas_bottle', 442.9, 793.1, Z, 0, False), ('cool_box', 440.8, 791.4, Z, 15, True),
        ('wood_crate', 441.9, 797.6, Z, 10, False), ('pallet_empty', 440.6, 794.0, Z, 80, False), ('jerry_cans', 443.8, 797.9, Z, 0, False),
        # The stash under the north lean-to: L3 loot.
        ('tarped_stack', 448.6, 798.0, Z, 0, False), ('weapon_crate', 447.4, 796.2, Z, 90, True), ('ammo_crate', 449.6, 796.0, Z, 15, True),
        ('weapon_case', 446.9, 797.9, Z, 0, True), ('ammo_crate', 448.2, 795.4, Z, -10, True),
        # Rubble in the breach.
        ('debris_pile', 448.3, 801.6, Z, 30, False),
    ]
    return rows, dict(bounds=RAIDER, barricade_segments=len(segs), entries=['gate (aisle, y 773.5-776.5)',
                     'south gap (x 444-446)', 'north breach (x 447-449.5)'], lights=lights,
                      lookout=[444.5 - 2.6, 790.6, Z + .9], stash=[448.0, 797.0, Z])


def squatter_camps(root, M, rng):
    rows = []
    lights = 0
    camps = []
    # 1. West wall strip, y 760..772: tarp lean-to, two sleepers, a drum, trolleys, laundry, rubbish.
    lean_to(root, M, 339.3, 760.0, 341.0, 768.0, 'w', rng)
    bedding(root, M, 340.4, 762.0, 0, rng)
    bedding(root, M, 340.4, 765.4, 4, rng)
    laundry(root, M, (342.6, 759.2), (342.6, 768.6), rng)
    rows += [('mattress', 340.5, 762.0, Z, 0, False), ('burn_drum', 343.2, 770.6, Z, 0, False), ('wire_trolley', 343.6, 758.0, Z, 30, False),
             ('wire_trolley_tipped', 342.2, 772.4, Z, 110, False), ('bin_bag_heap', 340.6, 773.4, Z, 10, False),
             ('backpack', 341.6, 767.8, Z, 60, True)]
    warm_light(root, (343.2, 770.6, Z + 1.2), 25, 6.0)
    lights += 1
    camps.append([339.3, 758.0, 344.5, 774.0])
    # 2. Central gap west of the lane, between columns at y 786..795: cardboard shelters, a mattress, a drum.
    cardboard_shelter(root, M, 374.6, 789.0, 90, rng)
    cardboard_shelter(root, M, 376.8, 792.6, 0, rng)
    rows += [('mattress', 377.0, 788.4, Z, 90, False), ('burn_drum', 378.4, 791.0, Z, 0, False),
             ('wire_trolley', 373.6, 794.2, Z, 160, False), ('flytip_pile', 372.8, 798.6, Z, 30, False),
             ('duffel_bag', 376.0, 787.0, Z, 20, True)]
    bedding(root, M, 377.0, 788.4, 90, rng)
    warm_light(root, (378.4, 791.0, Z + 1.2), 25, 6.0)
    lights += 1
    camps.append([372.0, 786.0, 379.6, 799.0])
    # 3. Cross zone north-west, y 826..836 between the columns: two ridge tents, a laundry line, a washing rack.
    ridge_tent(root, M, 349.6, 829.4, 0, M['canvas'])
    ridge_tent(root, M, 357.8, 834.0, 90, M['orange'])
    laundry(root, M, (353.75, 825.4), (353.75, 831.6), rng)
    rows += [('burn_drum', 351.2, 833.6, Z, 0, False), ('gas_bottle', 350.2, 832.6, Z, 0, False), ('cool_box', 352.4, 827.0, Z, 70, True),
             ('wire_trolley_tipped', 356.0, 828.4, Z, 30, False), ('rotary_washing_line', 360.4, 829.2, Z, 0, False),
             ('bin_bag_heap', 346.4, 835.6, Z, 0, False)]
    warm_light(root, (351.2, 833.6, Z + 1.2), 25, 6.0)
    lights += 1
    camps.append([346.0, 826.0, 362.0, 837.0])
    # 4. North-east, east wing by the north wall: lean-to, mattress, drum, trolley.
    lean_to(root, M, 424.0, 893.4, 429.0, 895.7, 'n', rng)
    bedding(root, M, 425.4, 893.9, 90, rng)
    rows += [('mattress', 427.4, 894.0, Z, 90, False), ('burn_drum', 429.8, 891.4, Z, 0, False),
             ('wire_trolley', 423.4, 890.6, Z, 200, False), ('flytip_pile', 431.2, 894.2, Z, 180, False)]
    warm_light(root, (429.8, 891.4, Z + 1.2), 25, 6.0)
    lights += 1
    camps.append([423.0, 889.5, 432.0, 895.7])
    return rows, dict(camps=camps, lights=lights)


def cars(bays, rng):
    """Cars in the marked bays (mixed colours, some burnt or looted with doors open) and three dumped askew."""
    kinds = ['burnt_car', 'sedan_car_graphite', 'suv_car_open', 'city_car_open', 'sedan_car_slate', 'estate_car_open',
             'pickup_truck_slate', 'suv_car_red', 'car_boot_open', 'sedan_car_sage', 'suv_car_cream', 'burnt_car',
             'pickup_truck_cream', 'sedan_car', 'suv_car_slate', 'city_car_open_b']
    rows = []
    # Every other bay only: a car with its doors open needs both neighbouring bays free.
    chosen = [b for b in bays if b['slot'] % 2 == (b['block'] % 2)][:16]
    for i, b in enumerate(chosen):
        x, y, _ = b['centre']
        kind = kinds[i % len(kinds)]
        yaw = (0 if b['block'] % 2 == 0 else 180) + rng.uniform(-6, 6)
        rows.append((kind, x, y, Z, yaw, kind in ('car_boot_open', 'estate_car_open')))
        if kind == 'car_boot_open':
            back = -1 if b['block'] % 2 == 0 else 1
            rows.append(('suitcase_roller_open', x + rng.uniform(-.5, .5), y + back * 2.9, Z, rng.uniform(0, 360), True))
    rows += [('burnt_car', 366.0, 812.4, Z, 32, False), ('panel_van_clay', 404.0, 831.0, Z, -18, False),
             ('suv_car_open', 392.6, 760.0, Z, 172, False)]
    return rows


def build(root, bays):
    rng = random.Random(29)
    M = mats()
    raider_rows, raider = raider_camp(root, M, rng)
    squat_rows, squat = squatter_camps(root, M, rng)
    car_rows = cars(bays, rng)
    rows = raider_rows + squat_rows + car_rows
    rows += [('traffic_cone', 384.0, 820.0, Z, 0, False), ('traffic_cone', 386.0, 822.2, Z, 40, False),
             ('water_barrier', 384.0, 827.0, Z, 90, False), ('wheelbarrow_tipped', 390.0, 864.0, Z, 120, False),
             ('wheelie_bin_lidded_tipped', 433.0, 852.0, Z, 60, False), ('debris_pile', 352.5, 846.0, Z, 40, False)]
    return rows, dict(raider_camp=raider, squatter_camps=squat, cars=len(car_rows), stand_ins=CAMP_SWAPS)
