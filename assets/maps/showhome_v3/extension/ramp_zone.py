"""The basement vehicle ramp at both ends (user feedback 2026-10-11: "the ramp and the area above and underground still
look low detail and bad").

- Street level: a concrete portal frame with a canopy over the ramp mouth, a hanging height bar (hazard striped, blank
  sign plate), wall lights on the piers, a channel drain across the road, kerbs and bollards either side, the pay
  station and a swung-open barrier (catalog placements, see placements()), stains and rubbish in the corners.
- The ramp: ribbed concrete with transverse grooves, wheel guards along both walls, handrails on the walls and on the
  parapet above, painted arrows per lane, bulkhead lights along the walls (some dead), water streaks, a speed hump.
- The foot: a sign gantry under the beam, a fire exit door in the east wall with its sign, extinguishers on the
  columns, puddles (decal spots, see decal_spots()).

The vehicle lanes' clear volumes (parking_basement.RAMP_CLEAR, 2.4 m proxies) stay free: everything here sits
outside them or above 2.6 m, and the speed hump is paint-thin visual only.
"""
import math
import random

import bpy

import common as C
import ext_common as E
import parking_basement as PARK
import basement_structure as BS

X0, Y0, X1, Y1 = PARK.RAMP_CLEAR            # 444.15, 849, 449.85, 867: the slope runs y0 (z 0) .. y1 (z -3.2)
CX0, CY0, CX1, CY1 = PARK.RAMP_EXCAVATION   # 443.85, 847, 450.15, 873


def slope_z(y):
    t = min(max((y - Y0) / (Y1 - Y0), 0), 1)
    return -3.2 * t


def mats():
    return dict(
        frame=E.tm('RampPortal', 'concrete', 'ext_concrete_formwork', (.95, .95, .97)),
        ribbed=E.tm('RampRibbed', 'concrete', 'ext_ramp_ribbed'),
        guard=E.tm('RampWheelGuard', 'concrete', 'ext_concrete_stained', (1.05, 1.02, .95)),
        hazard=PARK.BM['band'],
        paint=PARK.BM['paint_white'],
        yellow=PARK.BM['paint_yellow'],
        rail=C.material('RampRail', 'sheet_metal', None, (.5, .52, .52), rough=.45, metal=.7),
        sheet=C.material('RampCanopySheet', 'sheet_metal', None, (.32, .34, .35), rough=.5, metal=.5),
        sign=E.plain('RampSignBlank', 'sheet_metal', (.035, .06, .12), .45),
        grate=E.tm('RampGrate', 'metal_heavy', 'ext_grate'),
        door=E.plain('FireDoorSteel', 'metal_heavy', (.16, .05, .04), .5, .2),
        lamp=BS.emissive('RampBulkheadLens', (1.0, .9, .72), 7.0),
        lamp_dead=E.plain('RampBulkheadDead', 'plastic', (.3, .3, .28), .5),
        housing=C.material('RampBulkhead', 'plastic', None, (.12, .12, .12), rough=.6),
        red=E.plain('ColumnExtinguisher', 'sheet_metal', (.42, .03, .025), .45),
        exit=BS.emissive('RampExitSign', (.05, .75, .25), 6.0),
    )


def light(root, name, at, watts, rng_m):
    data = bpy.data.lights.new(name, 'POINT')
    data.energy = watts
    data.color = (1.0, .9, .74)
    data.shadow_soft_size = .15
    data.use_custom_distance = True
    data.cutoff_distance = rng_m
    ob = bpy.data.objects.new('EXT_' + name, data)
    bpy.context.scene.collection.objects.link(ob)
    ob.location = at
    ob.parent = root
    ob['part'] = 'parking_basement/ramp_lights'
    return ob


def portal(root, M):
    """Concrete frame over the ramp mouth at y 847, canopy projecting south over the approach."""
    y = CY0
    for xa, xb in ((CX0 - .55, CX0), (CX1, CX1 + .55)):
        E.box('EXT_RampPortalPier', (xa, y - .45, 0), (xb, y + .35, 3.75), M['frame'], root, col='concrete', bevel=.02)
    E.box('EXT_RampPortalLintel', (CX0 - .55, y - .45, 3.15), (CX1 + .55, y + .35, 3.95), M['frame'], root, col='concrete', bevel=.02)
    E.box('EXT_RampCanopy', (CX0 - .9, y - 4.2, 3.82), (CX1 + .9, y - .3, 3.98), M['frame'], root, col='concrete', bevel=.02)
    E.box('EXT_RampCanopyFascia', (CX0 - .95, y - 4.3, 3.7), (CX1 + .95, y - 4.18, 4.08), M['sheet'], root, bevel=.005)
    for x in (CX0 - .7, CX1 + .7):
        E.box('EXT_RampCanopyPost', (x - .1, y - 4.1, 0), (x + .1, y - 3.9, 3.82), M['rail'], root, col='sheet_metal', bevel=.01)
    # Blank sign plate on the lintel and a hanging height bar (striped) on two chains.
    E.box('EXT_RampPortalSign', (446.0, y - .47, 3.3), (448.0, y - .45, 3.8), M['sign'], root)
    E.box('EXT_RampHeightBar', (CX0 + .2, y - 2.2, 2.62), (CX1 - .2, y - 2.05, 2.77), M['hazard'], root, col='sheet_metal', repeat=1.0)
    for x in (CX0 + .5, CX1 - .5):
        E.tube('EXT_RampHeightBarChain', (x, y - 2.12, 2.77), (x, y - 2.12, 3.82), .012, M['rail'], root, sides=6)
    # Wall lights on the piers facing the approach; one is dead.
    for k, x in enumerate((CX0 - .27, CX1 + .27)):
        E.box('EXT_RampPierLight', (x - .12, y - .58, 2.55), (x + .12, y - .45, 2.75), M['housing'], root)
        E.box('EXT_RampPierLightLens', (x - .1, y - .6, 2.57), (x + .1, y - .58, 2.73), M['lamp'] if k == 0 else M['lamp_dead'], root)
        if k == 0:
            light(root, 'RampLight', (x, y - .8, 2.6), 60, 9.0)
    # Channel drain across the approach and kerbs along both road edges.
    E.box('EXT_RampApproachDrain', (CX0, y - 1.2, 0), (CX1, y - 1.0, .006), M['grate'], root, repeat=.6)
    for xa, xb in ((CX0 - .35, CX0 - .05), (CX1 + .05, CX1 + .35)):
        E.box('EXT_RampApproachKerb', (xa, y - 12.0, 0), (xb, y - .46, .15), M['guard'], root, col='concrete', bevel=.01)
        E.box('EXT_RampApproachKerbPaint', (xa, y - 12.0, .15), (xb, y - .46, .154), M['yellow'], root)


def ramp(root, M, rng):
    """Ribbed surface, wheel guards, handrails, arrows, bulkhead lights, streaks, speed hump."""
    # Ribbed skin 4 mm over the slope, UV metres with V up the slope (grooves run across).
    verts = [(X0, Y0, .004), (X1, Y0, .004), (X1, Y1, -3.196), (X0, Y1, -3.196)]
    ob = E.mesh('EXT_RampRibbedSurface', verts, [(0, 1, 2, 3)], M['ribbed'], root, uv=None)
    layer = ob.data.uv_layers.new(name='UVMap')
    run = math.hypot(Y1 - Y0, 3.2)
    uvs = [(0, run / 1.2), ((X1 - X0) / 1.2, run / 1.2), ((X1 - X0) / 1.2, 0), (0, 0)]
    for f in ob.data.polygons:
        for li in f.loop_indices:
            layer.data[li].uv = uvs[ob.data.loops[li].vertex_index]
    ob['part'] = 'parking_basement/vehicle_ramp'
    # Wheel guards: sloped kerbs along both walls (inside the 0.3 m between wall and clear lane? no: on the slope
    # edge, 0.25 wide, inside the clear width's outer 0.25 m, 0.18 high; the 2.4 m vehicle proxies run at the lanes'
    # quarter points, 1.4 m from the walls).
    for xa, xb in ((X0, X0 + .2), (X1 - .2, X1)):
        top = [(xa, Y0 - 1.5, .18), (xb, Y0 - 1.5, .18), (xb, Y0, .18), (xa, Y0, .18)]
        PARK._geometry(root, 'EXT_RampWheelGuardTop', top + [(x, y, 0) for x, y, _ in top], PARK._FACES, M['guard'], part='parking_basement/vehicle_ramp')
        sl = [(xa, Y0, .18), (xb, Y0, .18), (xb, Y1, -3.02), (xa, Y1, -3.02)]
        PARK._slope(root, 'EXT_RampWheelGuard', sl, M['guard'], .18, 'parking_basement/vehicle_ramp')
        fl = [(xa, Y1, -3.02), (xb, Y1, -3.02), (xb, CY1, -3.02), (xa, CY1, -3.02)]
        PARK._geometry(root, 'EXT_RampWheelGuardFoot', fl + [(x, y, -3.2) for x, y, _ in fl], PARK._FACES, M['guard'], part='parking_basement/vehicle_ramp')
    # Handrails on the inside of both walls, 1.0 m over the guards, and a railing along the parapets at grade.
    for x in (CX0 + .33, CX1 - .33):
        E.tube('EXT_RampHandrail', (x, Y0 - 1.0, 1.0), (x, Y1, -2.2), .024, M['rail'], root, sides=8)
        for k in range(10):
            y = Y0 + k * (Y1 - Y0) / 9
            z = slope_z(y) + 1.0
            wall = CX0 + .3 if x < 447 else CX1 - .3
            E.tube('EXT_RampHandrailBracket', (wall, y, z - .05), (x, y, z - .02), .012, M['rail'], root, sides=6)
    for x in (CX0 + .15, CX1 - .15):
        for y0, y1 in ((CY0, CY0 + 9), (CY0 + 9, CY0 + 18), (CY0 + 18, CY1)):
            E.tube('EXT_RampParapetRail', (x, y0, 1.45), (x, y1, 1.45), .025, M['rail'], root, sides=8, col='sheet_metal')
            E.tube('EXT_RampParapetRailMid', (x, y0, .9), (x, y1, .9), .02, M['rail'], root, sides=8)
            E.tube('EXT_RampParapetPost', (x, y0 + .1, .35), (x, y0 + .1, 1.45), .03, M['rail'], root, sides=8)
    # Arrows: inbound (down, north) on the west half, outbound (up, south) on the east half.
    for lane_x, up in ((X0 + (X1 - X0) * .25, False), (X0 + (X1 - X0) * .75, True)):
        for y in (Y0 + 4.0, Y0 + 12.0):
            z = slope_z(y) + .012
            s = -1 if up else 1
            pts = [(-.13, -.75), (.13, -.75), (.13, .1), (.42, .1), (0, .8), (-.42, .1), (-.13, .1)]
            pts = [(lane_x + px, y + s * py, slope_z(y + s * py) + .012) for px, py in pts]
            if up:
                pts = list(reversed(pts))
            PARK._paint(root, 'EXT_RampArrow', pts, M['paint'])
    # Bulkhead lights along both walls every 4.5 m, 2.0 m over the slope; one in three dead.
    for k, y in enumerate([Y0 + 1.5 + 4.5 * i for i in range(4)]):
        for side, x in enumerate((CX0 + .3, CX1 - .3)):
            z = slope_z(y) + 2.0
            d = .1 if side == 0 else -.1
            E.box('EXT_RampBulkhead', (min(x, x + d), y - .16, z - .09), (max(x, x + d), y + .16, z + .09), M['housing'], root)
            working = (k + side) % 3 != 2
            E.box('EXT_RampBulkheadLens', (min(x + d, x + d * 1.15), y - .13, z - .06), (max(x + d, x + d * 1.15), y + .13, z + .06),
                  M['lamp'] if working else M['lamp_dead'], root)
            if working and side == k % 2:
                light(root, 'RampLight', (x + d * 3, y, z - .1), 40, 7.0)
    # Water streaks down the inner wall faces.
    streak = E.tm('RampStreaks', 'concrete', 'ext_wall_streaks', alpha_clip=True)
    verts, faces, uvs = [], [], []
    for x, sign in ((CX0 + .302, 1), (CX1 - .302, -1)):
        for y in (Y0 + 2.0, Y0 + 9.0, Y0 + 14.5):
            if rng.random() < .25:
                continue
            ztop = .3
            zb = slope_z(y + 2) + .2
            n = len(verts)
            verts += [(x, y, zb), (x, y + 2, zb), (x, y + 2, ztop), (x, y, ztop)]
            faces.append((n, n + 1, n + 2, n + 3) if sign > 0 else (n + 3, n + 2, n + 1, n))
            uvs += [(0, 1 - (ztop - zb) / 2), (1, 1 - (ztop - zb) / 2), (1, 1), (0, 1)]
    ob = E.mesh('EXT_RampWallStreaks', verts, faces, streak, root, uv=None)
    layer = ob.data.uv_layers.new(name='UVMap')
    for f in ob.data.polygons:
        for li in f.loop_indices:
            layer.data[li].uv = uvs[ob.data.loops[li].vertex_index]
    # Speed hump at the foot: painted rubber, paint-thin (the vehicle proxies need a flat lane).
    E.box('EXT_RampSpeedHump', (X0 + .3, Y1 + 2.0, -3.2), (X1 - .3, Y1 + 2.45, -3.188), M['hazard'], root, repeat=1.0)


def foot(root, M):
    """Sign gantry under the beam north of the foot, fire exit door in the east wall, extinguishers on columns."""
    # North of the vehicle proxies' reach (lane samples end at y 873.4, radius 1.2), 2.05 m clear underneath.
    yb = 875.6
    E.box('EXT_RampGantryBeam', (CX0 - 1.0, yb - .06, -.80), (CX1 + .2, yb + .06, -.70), M['rail'], root)
    for x in (CX0 - .4, CX1 - .4):
        E.tube('EXT_RampGantryHanger', (x, yb, -.70), (x, yb, -.25), .015, M['rail'], root, sides=6)
    for k, x in enumerate((CX0 - .2, (CX0 + CX1) / 2 + .2)):
        E.box('EXT_RampGantrySign', (x, yb - .03, -1.15), (x + 1.8, yb + .03, -.80), M['sign'], root)
    arrow = E.tm('RampGantryArrow', 'plastic', 'ext_digits', alpha_clip=True)
    verts, faces, uvs = [], [], []
    for x in (CX0 + .7, (CX0 + CX1) / 2 + 1.1):
        n = len(verts)
        verts += [(x - .15, yb - .035, -1.12), (x + .15, yb - .035, -1.12), (x + .15, yb - .035, -.83), (x - .15, yb - .035, -.83)]
        faces.append((n, n + 1, n + 2, n + 3))
        u0, v0 = (10 % 4) / 4, 1 - (10 // 4 + 1) / 4
        uvs += [(u0, v0), (u0 + .25, v0), (u0 + .25, v0 + .25), (u0, v0 + .25)]
    ob = E.mesh('EXT_RampGantryArrows', verts, faces, arrow, root, uv=None)
    layer = ob.data.uv_layers.new(name='UVMap')
    for f in ob.data.polygons:
        for li in f.loop_indices:
            layer.data[li].uv = uvs[ob.data.loops[li].vertex_index]
    # Fire exit door set into the east wall north of the ramp foot (locked; no stair behind), exit sign above.
    xw = 451.0 - .30
    y0d, y1d = 885.0, 886.2
    E.box('EXT_FireDoorFrame', (xw - .06, y0d - .08, -3.2), (xw, y1d + .08, -1.05), M['rail'], root)
    E.box('EXT_FireDoorLeaf', (xw - .05, y0d, -3.19), (xw - .01, y1d, -1.12), M['door'], root, col='metal_heavy', walkable=False)
    E.box('EXT_FireDoorPushBar', (xw - .12, y0d + .1, -2.2), (xw - .08, y1d - .1, -2.15), M['rail'], root)
    E.box('EXT_FireDoorExitSign', (xw - .1, y0d + .2, -.95), (xw - .02, y1d - .2, -.75), M['exit'], root)
    # Extinguishers on the columns round the foot and along the cross lanes, facing the aisle.
    spots = [(438.0, 874.0), (438.0, 865.0), (430.5, 883.0), (388.0, 865.0), (380.0, 825.0), (388.0, 777.0),
             (430.5, 817.0), (353.75, 817.0), (405.75, 786.0)]
    n = 0
    for x, y in spots:
        f = y - BS.COLUMN - .005
        E.box('EXT_ColumnExtinguisherBracket', (x - .06, f - .04, -2.25), (x + .06, f, -2.15), M['rail'], root)
        can = C.bc.lathe('EXT_ColumnExtinguisher', [(0, 0), (.07, 0), (.075, .02), (.075, .48), (.045, .54), (.018, .58), (0, .58)],
                         loc=(x, f - .09, -2.75), steps=14, mat=M['red'])
        C.apply(can)
        can.parent = root
        can['part'] = 'parking_basement/ramp'
        n += 1
    return n


def placements():
    """(prop, x, y, z, yaw, lootable) rows for the ramp's catalog props."""
    y = CY0
    return [('ticket_machine', CX0 - 1.2, y - 3.2, 0, 90, False), ('boom_barrier', CX0 - 1.0, y - 8.6, 0, 90, False),
            ('bollard_steel', CX0 - 1.1, y - .9, 0, 0, False), ('bollard_steel', CX1 + 1.1, y - .9, 0, 0, False),
            ('bollard_steel', CX1 + 1.1, y - 3.6, 0, 0, False), ('bin_bag_heap', CX1 + 1.4, y - 5.2, 0, 30, False),
            ('flytip_pile', CX0 - 1.5, y - 6.8, 0, 200, False), ('traffic_cone', CX1 + .7, y - 7.4, 0, 0, False),
            ('extinguisher_cabinet', 450.69, 883.6, -3.2, 270, False)]


def decal_spots():
    """Stains and puddles: oil and washout under the canopy, a puddle at the ramp foot and by the drain."""
    return [(3, 446.2, 845.0, 1.2, .03), (2, 448.6, 842.4, 1.4, .03), (0, 447.0, 870.6, 2.4, -3.2),
            (0, 445.4, 876.5, 1.6, -3.2), (3, 448.8, 879.0, 1.1, -3.2)]


def build(root):
    rng = random.Random(61)
    M = mats()
    portal(root, M)
    ramp(root, M, rng)
    ext = foot(root, M)
    return dict(portal=True, ribbed_surface=True, handrails=True, arrows=4, column_extinguishers=ext,
                fire_exit_door=True, sign_gantry=True)
