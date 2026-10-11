"""The finished block's interiors (user request 2026-10-11): "only max 3 enterable apartments per floor; most can be
just closed, otherwise there are too many places for players to be".

Building 0 (x 345..371, y 750..804, five storeys) has nine flats per floor off one corridor (x 357.0..359.4): six
on the west side (W0..W5, 9 m deep each), three on the east (E0..E2) beside the lift and stair lobby. ENTERABLE picks
at most three per floor. Those are finished (set A, B or C of the furniture agent's units): a kitchen run on the
60 cm grid with wall units and hood, a dining table, a bathroom (shower, toilet, basin) behind its own partition, a
living room and one or two bedrooms, ceiling lights with real lights (some dead), abandoned clutter and loot.
Every other flat is shut: a solid locked door (a few boarded over) and no rooms behind it, and every window of a
shut flat shows blinds, a curtain or a blacked-out pane from inside (with a solid panel, so nobody climbs in).
The corridors get ceiling lights, the lift closed doors with call panels on the upper floors, floor-number plates and
a bank of mailboxes in the entrance lobby.

Local frame per flat: u runs from the facade's inner face into the flat (west flats: x = 345.3 + u; east flats:
x = 370.7 - u), v from the flat's south party wall (y = ya + v). Yaws are given for west flats; east flats mirror.
"""
import math
import random

import bpy

import common as C
import ext_common as E
import basement_structure as BS

LEVEL = 3.2
SLAB = .22
WEST = [(750.3, 759.0, 754.6), (759.0, 768.0, 763.5), (768.0, 777.0, 772.5), (777.0, 786.0, 781.5),
        (786.0, 795.0, 790.5), (795.0, 803.7, 799.4)]          # (ya, yb, corridor door centre)
EAST = [(763.0, 777.0, 770.0), (777.0, 790.0, 783.5), (790.0, 803.7, 797.0)]
ENTERABLE = {0: ['W2', 'W4', 'E0'], 1: ['W0', 'W3', 'E2'], 2: ['W1', 'W5', 'E1'], 3: ['W2', 'E0'], 4: ['W4', 'E2']}
SETS = {
    'A': dict(kit='', sofa='sofa', bed='bed', bed1='bed_single', wardrobe='wardrobe', dresser='dresser',
              night='nightstand', table='dining_table', chair='dining_chair', arm='armchair', rug='rug',
              lamp='floor_lamp', tlamp='table_lamp', pendant='pendant_dome', media='tv_unit', fridge='fridge_freezer',
              dish='dishwasher', hood='extractor_hood'),
    'B': dict(kit='_oak', sofa='sofa_oak', bed='bed_oak', bed1='bed_single_oak', wardrobe='wardrobe_oak',
              dresser='dresser_oak', night='nightstand_oak', table='dining_table_oak', chair='dining_chair_sage',
              arm='armchair_oak', rug='rug_oak', lamp='floor_lamp_oak', tlamp='table_lamp_oak', pendant='pendant_dome_oak',
              media='media_unit', fridge='fridge_freezer_oak', dish='dishwasher_oak', hood='extractor_hood_oak'),
    'C': dict(kit='_slate', sofa='sofa_slate', bed='bed_slate', bed1='bed_single_slate', wardrobe='wardrobe_slate',
              dresser='dresser_slate', night='nightstand_slate', table='dining_table_slate', chair='dining_chair_slate',
              arm='armchair_slate', rug='rug_slate', lamp='floor_lamp_slate', tlamp='table_lamp_slate',
              pendant='pendant_dome_slate', media='media_unit_slate', fridge='fridge_freezer_slate',
              dish='dishwasher_slate', hood='extractor_hood_slate'),
}


def flats():
    out = []
    for i, (ya, yb, door) in enumerate(WEST):
        out.append(dict(id='W%d' % i, side='W', ya=ya, yb=yb, door=door, room_u=5.9, corr_u=11.7, face=345.3,
                        corridor_x=357.0))
    for i, (ya, yb, door) in enumerate(EAST):
        out.append(dict(id='E%d' % i, side='E', ya=ya, yb=yb, door=door, room_u=5.3, corr_u=11.3, face=370.7,
                        corridor_x=359.4))
    return out


def enterable_ids(level):
    return set(ENTERABLE.get(level, []))


def to_world(f, u, v):
    x = f['face'] + u if f['side'] == 'W' else f['face'] - u
    return x, f['ya'] + v


def yaw_world(f, yaw):
    return (yaw if f['side'] == 'W' else -yaw) % 360


def windows(level):
    """Window openings of building 0 at a level: (face, centre, ua, za, ub, zb) in world terms."""
    z0 = 0 if level == 0 else level * LEVEL - SLAB
    sill = z0 + (.95 if level == 0 else 1.0 + SLAB)
    head = z0 + (2.45 if level == 0 else 2.55 + SLAB)
    out = []
    for face in ('W', 'E'):
        for k in range(12):
            c = 750.0 + 2.25 + 4.5 * k
            if face == 'E' and level == 0 and 752.1 - 1.3 < c < 756.6 + 1.3:
                continue
            out.append((face, c, c - .85, sill, c + .85, head))
    for face in ('S', 'N'):
        for c in (349.0, 358.2, 366.5):
            out.append((face, c, c - .8, sill, c + .8, head))
    return out


def window_flat(face, c):
    """Which flat a window lights (None for corridor, lobby or core)."""
    if face == 'W':
        return next(('W%d' % i for i, (ya, yb, _) in enumerate(WEST) if ya <= c < yb), None)
    if face == 'E':
        return next(('E%d' % i for i, (ya, yb, _) in enumerate(EAST) if ya <= c < yb), None)
    if face == 'S':
        return 'W0' if c < 356 else None
    return 'W5' if c < 356 else ('E2' if c > 359.5 else None)


# ------------------------------------------------------------------------------------------------ materials
def mats():
    return dict(
        partition=E.plain('PartitionDrywall', 'drywall', (.55, .53, .49), .85),
        tile=E.plain('BathroomTile', 'concrete', (.52, .55, .55), .35),
        door=E.tm('FlatDoor', 'wood_thick', 'ext_wood_grain', (1.3, 1.15, 1.0)),
        frame=E.plain('DoorFrameWhite', 'wood_thin', (.6, .59, .55), .5),
        board=E.tm('BoardedDoor', 'wood_thin', 'ext_wood_weathered'),
        blind=E.plain('WindowBlind', 'fabric', (.62, .6, .55), .7),
        blind_grey=E.plain('WindowBlindGrey', 'fabric', (.32, .33, .33), .7),
        curtain=[E.plain('Curtain' + n, 'fabric', c, .9) for n, c in
                 (('Rust', (.3, .09, .04)), ('Teal', (.04, .16, .17)), ('Sand', (.45, .36, .24)))],
        blackout=E.plain('Blackout', 'fabric', (.012, .012, .014), .9),
        steel=C.material('LiftSteel', 'sheet_metal', None, (.55, .56, .56), rough=.3, metal=.85),
        panel=E.plain('LiftPanel', 'plastic', (.05, .05, .055), .4),
        button=BS.emissive('LiftButton', (.9, .6, .2), 3.0),
        plate=E.plain('FloorPlate', 'sheet_metal', (.05, .06, .07), .45),
        digits=E.tm('FloorDigits', 'plastic', 'ext_digits', alpha_clip=True),
        mailbox=C.material('MailboxSteel', 'sheet_metal', None, (.36, .38, .4), rough=.45, metal=.6),
    )


def warm_light(root, at, watts, rng_m, name='FlatLight'):
    data = bpy.data.lights.new(name, 'POINT')
    data.energy = watts
    data.color = (1.0, .86, .68)
    data.shadow_soft_size = .2
    data.use_custom_distance = True
    data.cutoff_distance = rng_m
    ob = bpy.data.objects.new('EXT_' + name, data)
    bpy.context.scene.collection.objects.link(ob)
    ob.location = at
    ob.parent = root
    ob['part'] = 'apartment_interior/lights'
    return ob


def wall_box(root, name, lo, hi, mat, col='drywall'):
    ob = E.box(name, lo, hi, mat, root, col=col)
    ob['part'] = 'apartment_interior'
    return ob


# ------------------------------------------------------------------------------------------------ a finished flat
def finish_flat(root, M, f, level, set_id, rng, rows, lights):
    """Partitions, fittings (catalog rows), lights and clutter for one enterable flat."""
    S = SETS[set_id]
    z = level * LEVEL
    ceil = z + LEVEL - SLAB
    L = f['yb'] - f['ya']
    ru, cu = f['room_u'], f['corr_u']
    t = .1

    def P(pid, u, v, yaw=0.0, dz=0.0, loot=False):
        x, y = to_world(f, u, v)
        rows.append((pid, round(x, 3), round(y, 3), round(z + dz, 3), round(yaw_world(f, yaw), 2), loot))

    def W(name, u0, v0, u1, v1, z0=0.0, z1=None, mat=None):
        (xa, ya), (xb, yb) = to_world(f, u0, v0), to_world(f, u1, v1)
        wall_box(root, 'EXT_B0_L%d_%s_%s' % (level, f['id'], name), (min(xa, xb), min(ya, yb), z + z0),
                 (max(xa, xb), max(ya, yb), ceil if z1 is None else z + z1), mat or M['partition'])

    # Living room / bedroom partition in the outer room, a door gap near the room wall.
    vp = 5.4
    W('LivingBedWallA', 0.0, vp - t / 2, ru - 1.3, vp + t / 2)
    W('LivingBedWallB', ru - .4, vp - t / 2, ru - .06, vp + t / 2)
    W('LivingBedHead', ru - 1.3, vp - t / 2, ru - .4, vp + t / 2, 2.1)
    two_bed = L > 11
    if two_bed:
        vq = 9.6
        W('BedBedWallA', 0.0, vq - t / 2, ru - 1.3, vq + t / 2)
        W('BedBedWallB', ru - .4, vq - t / 2, ru - .06, vq + t / 2)
        W('BedBedHead', ru - 1.3, vq - t / 2, ru - .4, vq + t / 2, 2.1)
    # Bathroom in the inner room's far corner (by the room wall), tiled, door gap facing the hallway.
    bv = L - 2.5
    bu1 = ru + .06 + 2.7
    W('BathWallV', ru + .06, bv - t / 2, bu1 - .95, bv + t / 2)
    W('BathWallVHead', bu1 - .95, bv - t / 2, bu1, bv + t / 2, 2.1)
    W('BathWallU', bu1 - t / 2, bv, bu1 + t / 2, L - .06)
    for name, u0, v0, u1, v1 in (('TileA', ru + .07, bv + .06, ru + .08, L - .07), ('TileB', ru + .07, L - .08, bu1 - .06, L - .07)):
        W(name, u0, v0, u1, v1, 0, 2.0, M['tile'])
    P('shower', ru + .55, L - .55, 0)
    P('toilet', ru + 1.45, L - .45, 0)
    P('vanity_basin', bu1 - .45, L - .35, 0)
    # Kitchen run on the inner room's south party wall: 60 cm modules, wall units above, hood over the hob.
    k = S['kit']
    run = [S['fridge'], 'kitchen_drawer' + k, 'kitchen_sink_single' + k, S['dish'], 'kitchen_hob' + k,
           'kitchen_base_1door' + k, 'kitchen_drawer' + k]
    u = ru + .45
    for i, pid in enumerate(run):
        P(pid, u + .3, .42, 180, loot=(pid.startswith('kitchen_drawer') and i == 1))
        if pid.startswith('kitchen_hob'):
            P(S['hood'], u + .3, .28, 180, 1.58)
        elif i > 0:
            P('kitchen_wall_1door' + k, u + .3, .3, 180, 1.48)
        u += .6
    P('worktop_end' + k, u + .01, .42, 180)
    # Dining table and chairs in the middle of the inner room; a rug in the living room.
    du = (ru + cu) / 2
    P(S['table'], du, 3.1, 90)
    for du_, dv, yaw in ((-.72, -.45, 90), (-.72, .45, 90), (.72, -.45, 270)):
        P(S['chair'], du + du_, 3.1 + dv, yaw + rng.uniform(-8, 8))
    P(S['chair'], du + 1.2, 1.9, 200 + rng.uniform(-10, 10))     # one pushed away from the table
    # Living room (outer room, v 0..5.4): media unit on the party wall, sofa facing it, coffee table, armchair.
    P(S['media'], 2.9, .3, 180)
    if S['media'] == 'tv_unit':          # the media units carry their own TV; the low unit gets an old set on top
        P('tv_old', 2.6, .3, 180, .5)
    P(S['rug'], 2.9, 2.2, 0)
    P(S['sofa'], 2.9, 3.9, 0)
    P('coffee_table', 2.9, 2.2, 0)
    P(S['arm'], 4.8, 2.2, 270)
    P(S['lamp'], 4.6, 4.6, 0)
    P('bookcase', ru - .25, 1.6, 270)
    # Bedroom(s).
    v0, v1 = vp + .05, (9.6 if two_bed else L)
    P(S['bed'], 2.6, v1 - 1.15, 0)
    P(S['night'], 1.45, v1 - .3, 0)
    P(S['night'], 3.75, v1 - .3, 0)
    P(S['tlamp'], 1.45, v1 - .3, 0, .66)
    P(S['wardrobe'], 2.3, v0 + .45, 180)
    P(S['dresser'], ru - .35, v1 - 1.0, 270)
    if two_bed:
        P(S['bed1'], 1.6, L - 1.15, 0)
        P('chest_of_drawers', 3.6, L - .35, 0)
    # Lights: living, kitchen, dining, bedroom(s), bath, hall; a pendant prop and a real light each, some dead.
    spots = [('living', 2.9, 2.6, S['pendant']), ('kitchen', ru + 2.4, 1.2, 'flush_light'),
             ('dining', du, 3.1, S['pendant']), ('bed', 2.6, (v0 + v1) / 2, S['pendant']),
             ('bath', ru + 1.4, L - 1.25, 'flush_light'), ('hall', cu - 1.2, f['door'] - f['ya'], 'flush_light')]
    if two_bed:
        spots.append(('bed2', 2.6, (9.6 + L) / 2, 'flush_light'))
    for name, su, sv, pid in spots:
        h = .64 if pid.startswith('pendant') else .1
        P(pid, su, sv, 0, LEVEL - SLAB - h)
        if rng.random() < .75:
            x, y = to_world(f, su, sv)
            warm_light(root, (x, y, ceil - h - .15), 45 if name in ('living', 'dining') else 30, 6.0)
            lights.append(name)
    # Abandoned: boxes, a mattress on the floor, bags, laundry, rubbish; loot in a few spots.
    clutter = [('box_medium_open', .8, 4.9), ('box_small', .7, 4.2), ('laundry_basket', 3.8, v1 - 2.0),
               ('bin_bag_heap', ru + .9, bv - .9), ('holdall', 4.6, v1 - .6), ('box_large', ru + .6, 5.0)]
    for pid, cu_, cv in clutter:
        if rng.random() < .7:
            P(pid, cu_ + rng.uniform(-.2, .2), cv + rng.uniform(-.2, .2), rng.uniform(0, 360))
    loot = rng.choice([('weapon_case', 2.6, v1 - 1.2, 0, .55), ('ammo_box', 3.9, v0 + 1.1, 20, 0),
                       ('tool_chest', cu - .5, 4.4, 270, 0)])
    P(loot[0], loot[1], loot[2], loot[3], loot[4], True)
    if rng.random() < .5:
        P('floor_safe', .5, v0 + .5, 90, 0, True)
    P('backpack', 1.1, 1.0, rng.uniform(0, 360), 0, True)


# ------------------------------------------------------------------------------------------------ shut flats
def shut_door(root, M, f, level, rng):
    """Solid locked flat door in the corridor wall opening (collision), sometimes boarded over."""
    z = level * LEVEL
    x = f['corridor_x']
    c = f['door']
    lo, hi = (x - .03, c - .5, z), (x + .03, c + .5, z + 2.1)
    E.box('EXT_B0_L%d_%s_DoorShut' % (level, f['id']), lo, hi, M['door'], root, col='wood_thick')
    side = 1 if f['side'] == 'W' else -1          # the corridor is east of west flats, west of east flats
    hx = x + side * .045
    E.box('EXT_B0_FlatDoorHandle', (min(hx, hx + side * .04), c + .32, z + 1.0), (max(hx, hx + side * .04), c + .4, z + 1.04),
          M['steel'], root)
    if rng.random() < .25:
        for k in range(3):
            E.oriented_box('EXT_B0_DoorBoard', (x + side * .07, c, z + .55 + k * .55), (.03, 1.2, .16), 0, M['board'], root,
                           roll_deg=0, pitch_deg=rng.uniform(-14, 14))


def open_door(root, M, f, level, rng):
    """The enterable flat's door leaf stands open against the hallway wall (visual)."""
    z = level * LEVEL
    x = f['corridor_x']
    c = f['door']
    inward = 1 if f['side'] == 'E' else -1        # into the flat
    E.box('EXT_B0_FlatDoorOpen', (min(x, x + inward * .95), c + .44, z), (max(x, x + inward * .95), c + .48, z + 2.08), M['door'], root)


def cover_window(root, M, face, ua, za, ub, zb, rng):
    """Blinds, a curtain or a blacked-out pane inside a shut flat's window, with a solid panel behind (no entry)."""
    kind = rng.random()
    if face in ('W', 'E'):
        d = 345.23 if face == 'W' else 370.74
        inward = 1 if face == 'W' else -1
        lo_d, hi_d = sorted((d, d + inward * .03))

        def box(name, u0, z0, u1, z1, mat, col=None, depth=(lo_d, hi_d)):
            return E.box(name, (depth[0], u0, z0), (depth[1], u1, z1), mat, root, col=col)
    else:
        d = 750.23 if face == 'S' else 803.74
        inward = 1 if face == 'S' else -1
        lo_d, hi_d = sorted((d, d + inward * .03))

        def box(name, u0, z0, u1, z1, mat, col=None, depth=(lo_d, hi_d)):
            return E.box(name, (u0, depth[0], z0), (u1, depth[1], z1), mat, root, col=col)
    if kind < .55:
        box('EXT_B0_WindowBlind', ua, za, ub, zb, M['blind'] if rng.random() < .6 else M['blind_grey'], 'fabric')
        # Slats: thin horizontal lines every 6 cm, one or two hanging crooked.
        for k in range(int((zb - za) / .06)):
            zz = za + .03 + k * .06
            if rng.random() < .05:
                continue
            dd = (lo_d - inward * .004, lo_d) if inward > 0 else (hi_d, hi_d + .004)
            box('EXT_B0_WindowBlindSlat', ua + .02, zz, ub - .02, zz + .008, M['blind_grey'], None, sorted(dd))
    elif kind < .85:
        mat = rng.choice(M['curtain'])
        box('EXT_B0_CurtainBack', ua, za, ub, zb, M['blackout'], 'fabric')
        n = 7
        w = (ub - ua + .3) / n
        for k in range(n):
            off = (.04 if k % 2 else .0) * inward
            dd = sorted((lo_d - inward * (.06 + abs(off)), lo_d - inward * (.03 + abs(off))))
            box('EXT_B0_CurtainFold', ua - .15 + k * w, za - .1, ua - .15 + (k + 1) * w + .02, zb + .2, mat, None, dd)
    else:
        box('EXT_B0_WindowBlackout', ua, za, ub, zb, M['blackout'], 'fabric')


# ------------------------------------------------------------------------------------------------ shared spaces
def corridors(root, M, rng, lights):
    rows = []
    for level in range(5):
        z = level * LEVEL
        ceil = z + LEVEL - SLAB
        for y in (755.0, 765.0, 775.0, 785.0, 795.0):
            rows.append(('flush_light', 358.2, y, round(ceil - .1, 3), 0, False))
            if (int(y) // 10 + level) % 2 == 0:
                warm_light(root, (358.2, y, ceil - .25), 30, 6.0, 'CorridorLight')
                lights.append('corridor')
        rows.append(('flush_light', 361.2, 760.0, round(ceil - .1, 3), 0, False))
        warm_light(root, (361.2, 760.0, ceil - .25), 35, 7.0, 'CorridorLight')
        lights.append('lobby')
        # Floor-number plate by the lift (stencilled digit), a blank direction plate beside it.
        E.box('EXT_B0_FloorPlate', (363.3, 758.98, z + 1.55), (363.75, 759.0, z + 1.9), M['plate'], root)
        d = level
        u0, v0 = (d % 4) / 4, 1 - (d // 4 + 1) / 4
        ob = E.mesh('EXT_B0_FloorDigit', [(363.4, 758.975, z + 1.58), (363.65, 758.975, z + 1.58), (363.65, 758.975, z + 1.87),
                                          (363.4, 758.975, z + 1.87)], [(0, 1, 2, 3)], M['digits'], root, uv=None)
        layer = ob.data.uv_layers.new(name='UVMap')
        uvs = [(u0, v0), (u0 + .25, v0), (u0 + .25, v0 + .25), (u0, v0 + .25)]
        for f in ob.data.polygons:
            for li in f.loop_indices:
                layer.data[li].uv = uvs[ob.data.loops[li].vertex_index]
        # Lift doors (closed) with a call panel on the upper floors; the ground floor and basement keep the
        # routes' openings as they are.
        if level > 0:
            for xa, xb in ((363.9, 364.5), (364.5, 365.1)):
                E.box('EXT_B0_LiftDoor', (xa, 758.94, z), (xb, 758.99, z + 2.25), M['steel'], root, col='sheet_metal')
            E.box('EXT_B0_LiftCallPanel', (365.25, 758.97, z + 1.0), (365.4, 759.0, z + 1.3), M['panel'], root)
            E.box('EXT_B0_LiftCallButton', (365.3, 758.96, z + 1.12), (365.35, 758.97, z + 1.17), M['button'], root)
    # Mailboxes on the lobby's north wall at the entrance: 4 x 6 small steel doors.
    for i in range(6):
        for j in range(4):
            x0, z0 = 366.0 + i * .34, .9 + j * .3
            E.box('EXT_B0_Mailbox', (x0, 762.9, z0), (x0 + .32, 762.94, z0 + .28), M['mailbox'], root)
            E.box('EXT_B0_MailboxSlot', (x0 + .08, 762.885, z0 + .19), (x0 + .24, 762.9, z0 + .21), M['panel'], root)
    E.box('EXT_B0_MailboxBank', (365.95, 762.94, .85), (368.1, 763.0, 2.15), M['mailbox'], root, col='sheet_metal')
    return rows


def build(root):
    """Returns (catalog rows, report)."""
    rng = random.Random(53)
    M = mats()
    rows = []
    lights = []
    finished = []
    shut = 0
    sets = 'ABC'
    n = 0
    for level in range(5):
        open_ids = enterable_ids(level)
        for f in flats():
            if f['id'] in open_ids:
                set_id = sets[n % 3]
                n += 1
                finish_flat(root, M, f, level, set_id, rng, rows, lights)
                open_door(root, M, f, level, rng)
                finished.append(dict(level=level, flat=f['id'], set=set_id))
            else:
                shut_door(root, M, f, level, rng)
                shut += 1
        covered = 0
        for face, c, ua, za, ub, zb in windows(level):
            flat = window_flat(face, c)
            if flat and flat not in open_ids:
                cover_window(root, M, face, ua, za, ub, zb, rng)
                covered += 1
    rows += corridors(root, M, rng, lights)
    report = dict(enterable_per_floor={k: v for k, v in ENTERABLE.items()}, finished=finished, shut_flats=shut,
                  real_lights=len(lights), max_enterable_per_floor=max(len(v) for v in ENTERABLE.values()),
                  loot=sum(1 for r in rows if r[5]))
    return rows, report
