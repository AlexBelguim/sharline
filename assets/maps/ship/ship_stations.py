"""Locker (room 6): three gear lockers on the hull wall (Rain's stands open; the LOADOUT panel is on its door), the
mirror pad for the third-person loadout camera, a halo stand, a bench and coat hooks (LAYOUT.md section 3)."""
import math

from mathutils import Matrix, Vector

import ship_dressing as D
from ship_lib import (box, col_box, cylinder, ellipsoid, frame, light, look_at, node_extras, node_parent, node_pivot,
                      prop, ring, room, rrect, slab, socket, tube, wall_frame)
from ship_cockpit import screen_extras
from ship_shell import H, sign_plate

LX = 4.42          # locker fronts (they stand on the hull wall, x 4.42 .. 5.0)
LOCKERS = [(12.32, 13.22), (13.27, 14.17), (14.22, 15.12)]
PAD = (2.4, 15.0)


def closed_locker(y0, y1, k):
    box("slate", (LX, y0, 0), (5.0, y1, 2.16), bevel=.02)
    door(wall_frame((LX, (y0 + y1) / 2, 0), (-1, 0, 0)), y1 - y0 - .05)
    col_box("locker_%d" % k, (LX - .04, y0, 0), (5.0, y1, 2.16), "sheet_metal")


def door(F, w):
    """A closed locker door in frame F (u across, n out of the door, v up; origin at the door's bottom centre): sage
    paint, a wood inset, vent slots, a handle."""
    slab("paint_sage", rrect(-w / 2, w / 2, .08, 2.1, .06, 3), 0, .03, F, bevel=.008)
    slab("wood", rrect(-w / 2 + .08, w / 2 - .08, 1.05, 1.9, .04, 3), .03, .042, F, bevel=.004)
    for k in range(5):
        box("slate_d", (-w / 2 + .12, .03, .3 + k * .06), (w / 2 - .12, .036, .33 + k * .06), F)
    box("steel", (w / 2 - .1, .03, .95), (w / 2 - .07, .06, 1.2), F, bevel=.006)


def rain_locker(y0, y1):
    """Rain's locker, open: carcass with gear inside; the door swung 90 deg toward the room, its inner face (with the
    LOADOUT screen) facing the third-person camera."""
    w = y1 - y0 - .05
    # carcass (hollow)
    box("slate", (LX, y0, 0), (5.0, y0 + .03, 2.16), bevel=.006)
    box("slate", (LX, y1 - .03, 0), (5.0, y1, 2.16), bevel=.006)
    box("slate", (LX, y0, 2.12), (5.0, y1, 2.16), bevel=.006)
    box("slate", (LX, y0, 0), (5.0, y1, .08), bevel=.006)
    box("wood", (4.94, y0 + .03, .08), (4.97, y1 - .03, 2.12), grain=2)
    box("wood", (LX + .02, y0 + .03, 1.72), (4.94, y1 - .03, 1.75), grain=1)
    tube("steel", [(4.66, y0 + .03, 1.6), (4.66, y1 - .03, 1.6)], .012, 6)
    col_box("locker_rain_back", (4.9, y0, 0), (5.0, y1, 2.16), "sheet_metal")
    col_box("locker_rain_sides", (LX, y0, 0), (5.0, y0 + .03, 2.16), "sheet_metal")
    col_box("locker_rain_sides2", (LX, y1 - .03, 0), (5.0, y1, 2.16), "sheet_metal")
    # gear: a jacket on the rail, a halo emitter puck and a box on the shelf, boots and a backpack below
    jacket(Vector((4.66, (y0 + y1) / 2 - .12, 1.6)))
    cylinder("paint_sage_d", (4.7, (y0 + y1) / 2 + .2, 1.75), .09, .04, seg=18, bevel=.01)
    ring("led_violet", [(math.cos(a) * .07, math.sin(a) * .07) for a in [2 * math.pi * k / 18 for k in range(18)]],
         [(math.cos(a) * .055, math.sin(a) * .055) for a in [2 * math.pi * k / 18 for k in range(18)]], 0, .006,
         frame((4.7, (y0 + y1) / 2 + .2, 1.79), (1, 0, 0), (0, 0, 1)))
    box("paint_clay", (4.55, (y0 + y1) / 2 - .3, 1.75), (4.85, (y0 + y1) / 2 - .05, 1.92), bevel=.02)
    for dy in (-.08, .08):
        box("dark", (4.55, (y0 + y1) / 2 + .2 + dy - .05, .08), (4.82, (y0 + y1) / 2 + .2 + dy + .05, .2), bevel=.03, segs=2)
    prop("backpack", (4.7, (y0 + y1) / 2 - .2, .08), yaw=90, collide=False)
    # the open door (hinged at the front edge, y1 side)
    node = "DOOR_locker"
    F = frame((LX - w / 2, y1, 0), (1, 0, 0), (0, -1, 0))   # inner face toward -Y (the camera), u = +X, v = +Z
    # build the door with its outer face at n = -0.03 .. 0: the door plate itself
    slab("paint_sage", rrect(-w / 2, w / 2, .08, 2.1, .06, 3), -.03, 0, F, bevel=.008, node=node)
    slab("paint_cream_l", rrect(-w / 2 + .05, w / 2 - .05, .16, 2.02, .05, 3), 0, .012, F, node=node)
    Fo = frame((LX - w / 2, y1 + .03, 0), (-1, 0, 0), (0, 1, 0))  # the outer face (toward +Y)
    slab("wood", rrect(-w / 2 + .08, w / 2 - .08, 1.05, 1.9, .04, 3), 0, .012, Fo, bevel=.004, node=node)
    for k in range(5):
        box("slate_d", (-w / 2 + .12, 0, .3 + k * .06), (w / 2 - .12, .006, .33 + k * .06), Fo, node=node)
    box("steel", (w / 2 - .1, 0, .95), (w / 2 - .07, .03, 1.2), Fo, bevel=.006, node=node)
    # the LOADOUT panel on the inner face
    sw, sh = .5, .75
    sc = Vector((LX - w / 2, y1 - .013, 1.32))
    slab("wood", rrect(-sw / 2 - .04, sw / 2 + .04, 1.32 - sh / 2 - .04, 1.32 + sh / 2 + .04, .05, 3), .012, .02, F, node=node)
    slab("scr_locker", rrect(-sw / 2, sw / 2, 1.32 - sh / 2, 1.32 + sh / 2, .03, 3), .02, .026, F, node="SCREEN_locker",
         uv_fit="front")
    screen_extras("SCREEN_locker", sc - Vector((0, .013, 0)), Vector((0, -1, 0)), Vector((1, 0, 0)), sw, sh, tab="LOADOUT",
                  note="on the open locker door; the third-person camera puts it on the right half of the view")
    node_pivot(node, (LX, y1, 0))
    node_parent("SCREEN_locker", node)
    node_extras(node, kind="hinged_door", state="open", hinge_axis_design=[0, 0, 1], open_angle_deg=90,
                note="Rain's locker door, open 90 deg; rotate about the pivot's +Z (design) by +90 deg to close")
    col_box("locker_rain_door", (LX - w, y1, 0), (LX, y1 + .035, 2.12), "sheet_metal", parent=node)


def jacket(c):
    """A jacket on a hanger: shoulders, body, sleeves, in clay with a sage collar."""
    box("paint_clay", (c.x - .06, c.y - .2, c.z - .7), (c.x + .06, c.y + .2, c.z - .05), bevel=.05, segs=2)
    for s in (-1, 1):
        box("paint_clay", (c.x - .05, c.y + s * .2 - .05, c.z - .62), (c.x + .05, c.y + s * .2 + .05, c.z - .1), bevel=.04, segs=2)
    box("fab_sage_d", (c.x - .065, c.y - .1, c.z - .14), (c.x + .065, c.y + .1, c.z - .04), bevel=.03, segs=2)
    tube("steel", [(c.x, c.y - .2, c.z - .06), (c.x, c.y, c.z + .02), (c.x, c.y + .2, c.z - .06)], .006, 5)


def mirror_pad(x, y):
    """The mirror pad: a low round platform with a sage glow ring; a ring light in the ceiling above it."""
    cylinder("slate", (x, y, 0), .58, .04, seg=36, bevel=.012)
    cylinder("wood", (x, y, .04), .5, .03, seg=36, bevel=.008)
    ring("pad_glow", [(math.cos(a) * .56, math.sin(a) * .56) for a in [2 * math.pi * k / 36 for k in range(36)]],
         [(math.cos(a) * .52, math.sin(a) * .52) for a in [2 * math.pi * k / 36 for k in range(36)]], .04, .05,
         frame((x, y, 0), (1, 0, 0), (0, 0, 1)))
    col_box("locker_pad", (x - .5, y - .5, 0), (x + .5, y + .5, .07), "metal_heavy", walkable=True)
    # ceiling ring light
    M = frame((x, y, H), (1, 0, 0), (0, 0, -1))
    ring("slate", [(math.cos(a) * .52, math.sin(a) * .52) for a in [2 * math.pi * k / 36 for k in range(36)]],
         [(math.cos(a) * .4, math.sin(a) * .4) for a in [2 * math.pi * k / 36 for k in range(36)]], 0, .04, M)
    ring("light_strip", [(math.cos(a) * .49, math.sin(a) * .49) for a in [2 * math.pi * k / 36 for k in range(36)]],
         [(math.cos(a) * .43, math.sin(a) * .43) for a in [2 * math.pi * k / 36 for k in range(36)]], .04, .05, M)


def halo_stand(x, y):
    """A stand holding a spare halo ring (decor: the halo is equipment any agent can wear)."""
    cylinder("slate", (x, y, 0), .2, .03, seg=18, bevel=.008)
    cylinder("slate", (x, y, .03), .025, 1.3, seg=10)
    cylinder("wood", (x, y, .9), .035, .3, seg=10)
    # a soft display head under the halo, so it reads as worn equipment
    ellipsoid("fab_cream", (x, y, 1.48), (.1, .115, .14), seg=16, rings=10)
    cylinder("fab_cream", (x, y, 1.3), .05, .1, seg=12)
    loop_o = [(math.cos(a) * .2, math.sin(a) * .2) for a in [2 * math.pi * k / 32 for k in range(32)]]
    loop_i = [(math.cos(a) * .165, math.sin(a) * .165) for a in [2 * math.pi * k / 32 for k in range(32)]]
    M = frame((x, y, 1.74), (1, 0, 0), (0, 0, 1)) @ Matrix.Rotation(math.radians(-14), 4, "X")
    ring("paint_cream_l", loop_o, loop_i, 0, .035, M)
    ring("led_sage", [(math.cos(a) * .19, math.sin(a) * .19) for a in [2 * math.pi * k / 32 for k in range(32)]],
         [(math.cos(a) * .175, math.sin(a) * .175) for a in [2 * math.pi * k / 32 for k in range(32)]], .035, .04, M)
    col_box("locker_halostand", (x - .2, y - .2, 0), (x + .2, y + .2, 1.7), "sheet_metal")


def build():
    room("locker")
    for k, (y0, y1) in enumerate(LOCKERS[:2]):
        closed_locker(y0, y1, k)
        Mf = wall_frame((LX, 0, 0), (-1, 0, 0))
        sign_plate(Mf, -(y0 + y1) / 2, 2.0, .03, 1, 4, size=.12)
    rain_locker(*LOCKERS[2])
    mirror_pad(*PAD)
    halo_stand(1.55, 15.5)
    # a slatted bench in front of the closed lockers
    for k in range(4):
        box("wood", (3.35 + k * .1, 12.45, .42), (3.43 + k * .1, 14.05, .46), bevel=.008, grain=1)
    for yy in (12.55, 13.95):
        box("slate", (3.33, yy - .03, 0), (3.75, yy + .03, .42), bevel=.008)
    col_box("locker_bench", (3.33, 12.45, 0), (3.75, 14.05, .46), "wood_thick")
    D.blanket_fold((3.55, 13.6, .46), .3, .4, .06, "fab_sage_d", "fab_clay")
    # coat hooks on the front partition with a scarf and a cap
    Mf = wall_frame((0, 12.06, 0), (0, 1, 0))                     # u = -X
    box("wood", (-2.6, 0, 1.62), (-1.35, .03, 1.76), Mf, bevel=.006)
    for u in (-2.45, -2.0, -1.55):
        tube("brass", [tuple(Mf @ Vector((u, .03, 1.69))), tuple(Mf @ Vector((u, .1, 1.72))), tuple(Mf @ Vector((u, .1, 1.78)))], .008, 5)
    box("fab_clay", (1.95, 12.1, .95), (2.06, 12.16, 1.7), bevel=.02)                 # a scarf
    ellipsoid("fab_sage_d", (1.55, 12.16, 1.68), (.1, .09, .06), seg=12, rings=6, zmin=0)  # a cap
    D.potted_plant((1.35, 15.65, 0), "locker_floor_plant", size=1.3)
    D.hanging_plant((4.0, 15.55, H), "locker_hang", drop=.6)
    D.rug_oval((3.0, 13.3, 0), 1.2, 2.0, "fab_sage_d", "fab_cream")
    # lights: the key light on the pad casts shadows (the second shadowed light in the ship)
    light("LIGHT_locker_key", (2.6, 13.85, 2.66), 70, 6.0, shadows=True, kind="SPOT", aim=(2.4, 15.0, 1.0), spot_deg=55,
          radius=.1)
    light("LIGHT_locker_fill", (3.8, 13.3, 2.55), 18, 5.0)
    # sockets: Rain stands on the pad facing the camera; the camera frames her and the open locker door
    socket("STATION_locker", (PAD[0], PAD[1], .07), (0, -1, 0), key="K", tab="LOADOUT", sit=False, cam="CAM_locker",
           third_person=True, interact_design=[4.0, 14.67, 0.0],
           note="Rain on the mirror pad, facing the camera; press K at the locker or anywhere in the room")
    eye = Vector((2.55, 12.45, 1.42))
    socket("CAM_locker", tuple(eye), look_at(eye, (2.75, 15.0, 1.0)), kind="camera", fov_v_deg=60.0,
           note="third person: Rain left of centre with halo and weight class readable; the open locker door with "
                "SCREEN_locker on the right half")
