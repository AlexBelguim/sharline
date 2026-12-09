#!/usr/bin/env python3
"""SKYFOOT's story dressing (STORY_LAYOUT 3 and 4): one `dressing/story_<zone>.ron` a zone, each piece placed by
hand with the reason it is there. Run through `gen_dressing.py` (it calls `main()` here after the roads).

A `cluster` only where a camp's small things fall as they like: the culvert squat, the salvage camp, the camp tip
(STORY_LAYOUT 12). Pieces the kit does not have yet use the fallbacks of STORY_LAYOUT 12.1 (listed in `FALLBACKS`).
"""
import math
import random
import os
import re

import gen_dressing
from gen_dressing import Doc, f, val

# the stand-ins used here for pieces the kit does not have (STORY_LAYOUT 12.1), for the as-built notes
FALLBACKS = {
    "boulder": "rock (a mossless desert rock up to 4 m is requested)",
    "crate_stack": "crates",
    "drum_group": "drums",
    "shed": "site_cabin",
    "cargo walker": "machine_wreck kind hound at its largest",
    "cargo_pod": "container",
    "rod rests, bolt cutters, jack, bedroll, tally marks": "left out (no pieces)",
    "fire_small": "drums (a burn barrel)",
    "cool box": "twistlock_bin",
    "low block walls": "jersey_barrier at its lowest",
    "the trench itself": "left out (no terrain cut yet): its excavator, pipes and tape stand",
    "tarp_shelter": "tent kind tarp",
    "building_shell": "Spindle keeps its own buildings",
    "the winch house": "site_cabin (lift_incline's solid rails would fill the mover's track)",
}


def P(kit, size=None, at=None, yaw=None, id=None, **settings):
    """A cluster's piece."""
    s = 'kit: "%s"' % kit
    if id:
        s = 'id: "%s", ' % id + s
    if at is not None:
        s += ", at: [%s, %s]" % (f(float(at[0])), f(float(at[1])))
    if yaw is not None:
        s += ", yaw_deg: %s" % f(float(yaw))
    if size:
        t = "(%s, %s, %s)" % tuple(f(float(v)) for v in size)
        s += ", size: (%s, %s)" % (t, t)
    if settings:
        s += ", settings: {%s}" % ", ".join('"%s": %s' % (k, val(v)) for k, v in settings.items())
    return "(" + s + ")"


def ring(kit, size, count, radius, arc):
    """A cluster's loose ring: `count` (lo, hi) pieces `radius` (lo, hi) m out, over `arc` (from, to) degrees."""
    return P(kit, size)[:-1] + ", count: (%d, %d), radius_m: (%s, %s), arc_deg: (%s, %s))" % (
        count[0], count[1], f(float(radius[0])), f(float(radius[1])), f(float(arc[0])), f(float(arc[1])))


def cluster(d, id, at, yaw, purpose, about, centre, parts=(), rings=(), radius=10.0, seed=1):
    assert '"' not in about
    r = '(id: "%s", tool: "cluster", at: [%s, %s], yaw_deg: %s, seed: %d, purpose: "%s",\n' % (
        id, f(float(at[0])), f(float(at[1])), f(float(yaw)), seed, purpose)
    r += '         about: "%s",\n         centre: %s' % (about, centre)
    if parts:
        r += ",\n         parts: [%s]" % ",\n                 ".join(parts)
    if rings:
        r += ",\n         ring: [%s]" % ",\n                ".join(rings)
    r += ",\n         radius_m: %s)" % f(float(radius))
    d.rule(r)


def ring_pts(cx, cy, r, n, start_deg):
    return [(cx + r * math.cos(math.radians(start_deg + 360.0 * i / n)),
             cy + r * math.sin(math.radians(start_deg + 360.0 * i / n))) for i in range(n + 1)]


def along(pts, s):
    """The point `s` metres along a polyline, and its heading in degrees."""
    for a, b in zip(pts, pts[1:]):
        l = math.dist(a, b)
        if s <= l:
            t = s / l
            return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t), math.degrees(
                math.atan2(b[1] - a[1], b[0] - a[0]))
        s -= l
    a, b = pts[-2], pts[-1]
    return b, math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))


def side(p, yaw, d):
    """`d` metres to the left of heading `yaw` from `p` (negative: to the right)."""
    a = math.radians(yaw + 90.0)
    return p[0] + d * math.cos(a), p[1] + d * math.sin(a)


PICKUP = (5.2, 2.0, 1.9)
CAR = (4.3, 1.8, 1.45)
VAN = (5.2, 2.1, 2.55)
BUS = (12.0, 2.55, 3.4)
COACH = (12.5, 2.55, 3.6)


# ------------------------------------------------------------------------------------------------ 3.1-3.2 the Anchor
def anchor():
    d = Doc("story_anchor", "the Anchor inside the Line fence: the reel yard, the ballast stack, the pod cradles on "
            "the rail spur, the winch lorry (STORY_LAYOUT 3.1, 3.2).")
    d.note("the reel yard west of the hall: twelve spare guy-cable reels in rows, as the crane set them down")
    n = 0
    for j, y in enumerate((556.0, 567.0, 578.0, 591.0)):
        for i, x in enumerate((432.0, 444.0, 456.0)):
            d.piece("anchor_reel_%d" % n, "cable_reel", x + (0.6 if j % 2 else 0.0), y, (1.8, 3.0, 3.0), 90.0)
            n += 1
    d.note("the ballast stack north-east of the hall: counterweight blocks 2 m high, waiting for the Tension Bay "
           "(stand-in: crates as concrete blocks until a block piece exists)")
    n = 0
    for j, y in enumerate((710.0, 717.0, 726.0)):
        for i, x in enumerate((542.0, 551.0, 560.0, 569.0)):
            if (i, j) in ((3, 2), (0, 2)):
                continue
            d.piece("anchor_ballast_%d" % n, "crates", x, y, (4.0, 3.0, 2.0), 0.0 if j != 1 else 2.0)
            n += 1
    d.note("pod cradles along the rail spur inside the east gate: finished pods waiting for a car")
    for i, (x, y) in enumerate(((570.0, 486.0), (577.0, 486.0), (570.0, 455.0))):
        d.piece("anchor_pod_%d" % i, "container", x, y, (6.06, 2.44, 2.59), 0.0,
                settings={"colour": 3, "snow_cap": False})
    d.note("the winch service lorry parked at the west drum, its crew's tool chest beside it")
    d.piece("anchor_winch_lorry", "truck", 431.0, 538.0, (10.0, 2.5, 3.2), 90.0, settings={"kind": "flat"})
    d.piece("anchor_winch_tools", "twistlock_bin", 434.6, 531.0, (1.2, 1.0, 0.95), 90.0)
    d.write()


# ------------------------------------------------------------------------------------------------ 3.3 the Dispatch Tower
def tower():
    d = Doc("story_tower", "the Dispatch Tower's forecourt: the staff car park, the flagpoles, the security booth on "
            "the West Road (STORY_LAYOUT 3.3). The shutters and the closed roof are the map's own (set pieces).")
    d.note("the staff car park west of the tower: a few cars still in their reserved bays (stand-in for car: "
           "pickups and vans)")
    d.piece("tower_car_0", "car", 262.0, 489.0, CAR, 90.0, settings={"kind": "sedan", "colour": 1})
    d.piece("tower_car_1", "service_van", 271.0, 488.5, VAN, 90.0)
    d.piece("tower_car_2", "car", 292.0, 522.0, CAR, 270.0, settings={"kind": "hatch", "colour": 3})
    d.note("the flagpole row along the road front: the Authority's flags, faded")
    d.piece("tower_flags", "flag_line", 309.0, 524.0, (10.0, 0.3, 2.2), 0.0, collides=False,
            settings={"kind": "flags", "every_m": 3.0})
    d.note("the security booth on the West Road at the forecourt's edge")
    d.piece("tower_booth", "gate_booth", 300.0, 511.5, (2.6, 1.9, 3.05), 0.0)
    d.write()


# ------------------------------------------------------------------------------------------------ 3.5 the Pod Works
def podworks():
    d = Doc("story_podworks", "outside the Pod Works: the staff car park on the north apron, the finished pods on "
            "cradles, the scrap bay at the east end (STORY_LAYOUT 3.5).")
    d.note("the staff car park on the north apron, between the hangar and the yard road")
    d.piece("pw_car_0", "car", 716.0, 288.0, CAR, 90.0, settings={"kind": "sedan", "colour": 2})
    d.piece("pw_car_1", "truck", 725.0, 289.0, PICKUP, 90.0, settings={"kind": "pickup", "colour": 0})
    d.piece("pw_car_2", "service_van", 743.0, 288.5, VAN, 90.0)
    d.note("finished pods on their cradles in a row along the apron, waiting for the rail dock")
    for i, x in enumerate((792.0, 800.0, 808.0, 824.0)):
        d.piece("pw_pod_%d" % i, "container", x, 289.0, (6.06, 2.44, 2.59), 90.0,
                settings={"colour": 3, "snow_cap": False})
    d.note("the scrap bay at the east end: where the works' skips belong, offcuts heaped beside them")
    d.piece("pw_skip_0", "skip", 878.0, 160.0, (4.0, 2.0, 1.75), 90.0)
    d.piece("pw_skip_1", "skip", 878.5, 170.0, (4.0, 2.0, 1.75), 90.0)
    d.piece("pw_skip_2", "skip", 878.0, 193.0, (4.0, 2.0, 1.75), 84.0)
    d.piece("pw_scrap", "scrap_heap", 878.0, 181.0, (6.0, 4.0, 1.6), 95.0, settings={"kind": "scrap"})
    d.write()


# ------------------------------------------------------------------------------------------------ 3.6 the Power Plant
def plant():
    d = Doc("story_plant", "the plant compound: the head of the Last Queue (the two buses inside the south gate) "
            "and the luggage at the foot of the Lamp House stair (STORY_LAYOUT 3.6).")
    road = [(860, 616), (845, 650), (840, 660), (828, 690)]
    d.note("the last two buses, inside the south gate, doors open, pointed at the Lamp House")
    for i, s in enumerate((12.0, 30.0)):
        p, yaw = along(road, s)
        x, y = side(p, yaw, -6.0)
        d.piece("plant_bus_%d" % i, "truck", x, y, BUS, yaw, settings={"kind": "bus", "colour": 2})
    d.note("the luggage at the foot of the Lamp House stair: nothing went up the beam but people")
    d.piece("plant_luggage_0", "luggage_pile", 819.5, 697.0, (5.0, 2.6, 1.1), 90.0,
            settings={"count": 40, "spill": 0.5, "layout": "heap"})
    d.piece("plant_luggage_1", "luggage_pile", 819.0, 703.5, (3.0, 2.0, 0.8), 60.0,
            settings={"count": 14, "spill": 0.7, "layout": "heap"})
    d.write()


# ------------------------------------------------------------------------------------------------ 3.8 the Drop
DROP = (93.0, 106.0)


def drop():
    d = Doc("story_drop", "the Drop: the investigators' cordon round the crater, their tents, genset, light towers "
            "and marker cones, the flatbed with the pods they got out (STORY_LAYOUT 3.8).")
    cx, cy = DROP
    d.note("the cordon of mesh panels round the crater, open to the north-east where the recovery track comes in")
    pts = ring_pts(cx, cy, 30.0, 12, 30.0)
    for i, (a, b) in enumerate(zip(pts, pts[1:])):
        if i == 11:  # 0-30 deg: the gap at the recovery track
            continue
        state = "leaning" if i in (4, 7) else "standing"
        yaw = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
        d.piece("drop_cordon_%d" % i, "fence_chain_link", (a[0] + b[0]) / 2, (a[1] + b[1]) / 2,
                (math.dist(a, b) - 0.4, 0.2, 2.0), yaw, settings={"state": state})
    d.note("the investigators' camp at the gap: two tents, a genset, two light towers aimed at the wreck")
    d.piece("drop_tent_0", "tent", 128.0, 124.0, (3.6, 2.6, 2.2), 200.0, settings={"kind": "ridge", "paint": "blue"})
    d.piece("drop_tent_1", "tent", 135.0, 129.0, (3.6, 2.6, 2.2), 215.0, settings={"kind": "ridge", "paint": "blue"})
    d.piece("drop_genset", "genset", 130.0, 100.0, (3.2, 1.3, 1.9), 10.0)
    d.piece("drop_light_0", "light_tower", 118.0, 88.0, (3.0, 2.0, 8.6), 140.0)
    d.piece("drop_light_1", "light_tower", 72.0, 126.0, (3.0, 2.0, 8.6), 320.0)
    d.note("numbered marker cones through the debris, where the pods burst (south-west, the way the car travelled)")
    for i, (x, y, yaw) in enumerate(((78.0, 92.0, 30.0), (70.0, 104.0, 75.0), (82.0, 84.0, 10.0), (103.0, 87.0, 120.0))):
        d.piece("drop_cones_%d" % i, "cones", x, y, (2.2, 0.8, 0.75), yaw)
    d.note("the flatbed on the recovery track, loaded with what they got out; two pods wait beside it")
    d.piece("drop_flatbed", "truck", 154.0, 123.0, (10.0, 2.5, 3.0), 186.0, settings={"kind": "flat"})
    d.piece("drop_pod_0", "container", 152.0, 130.0, (6.06, 2.44, 2.59), 180.0, settings={"colour": 3, "snow_cap": False})
    d.piece("drop_pod_1", "container", 160.0, 133.5, (6.06, 2.44, 2.59), 170.0, settings={"colour": 3, "snow_cap": False})
    d.write()


# ------------------------------------------------------------------------------------------------ 3.9 the Visitor Centre
def visitor():
    d = Doc("story_visitor", "the Visitor Centre's coach park and the Departure Plaza (STORY_LAYOUT 3.9; small "
            "point 17, the Plaza stop).")
    d.note("the coach park: the two coaches that did not leave, and a few cars")
    d.piece("vc_coach_0", "truck", 560.0, 196.0, COACH, 90.0, settings={"kind": "coach", "colour": 4})
    d.piece("vc_coach_1", "truck", 567.0, 197.5, COACH, 92.0, settings={"kind": "coach", "colour": 4})
    d.piece("vc_car_0", "car", 593.0, 204.0, CAR, 90.0, settings={"kind": "hatch", "colour": 4})
    d.piece("vc_car_1", "service_van", 600.5, 203.0, VAN, 95.0)
    d.note("17, the Plaza stop: the site shuttle at its stop, doors open, beside the ticket kiosks, the vending "
           "machines and the departure board")
    d.piece("p17_shuttle", "truck", 436.0, 313.0, (10.0, 2.55, 3.3), 0.0, settings={"kind": "bus", "colour": 1})
    d.piece("p17_shelter", "bus_shelter", 434.0, 319.0, (4.2, 1.7, 2.65), 0.0)
    d.piece("p17_kiosk_0", "gate_booth", 452.0, 304.0, (2.2, 1.8, 2.8), 0.0)
    d.piece("p17_kiosk_1", "gate_booth", 456.5, 304.0, (2.2, 1.8, 2.8), 0.0)
    d.piece("p17_vending_0", "vending", 446.0, 321.0, (0.95, 0.8, 1.9), 270.0)
    d.piece("p17_vending_1", "vending", 447.2, 321.0, (0.95, 0.8, 1.9), 270.0)
    d.piece("p17_board", "sign_board", 442.0, 321.5, (2.4, 0.3, 2.4), 0.0, settings={"kind": "map_board"})
    d.note("the bike racks' last two bicycles")
    d.piece("p17_bike_0", "bicycle", 430.6, 319.4, (1.8, 0.5, 1.05), 92.0, settings={"colour": 1})
    d.piece("p17_bike_1", "bicycle", 429.4, 320.2, (1.8, 0.5, 1.05), 70.0, settings={"colour": 3, "lying": True})
    d.write()


# ------------------------------------------------------------------------------------------------ 3.11 the Weather Station
def weather():
    d = Doc("story_weather", "the Weather Station on its bluff: the windsock and the forecasters' instruments "
            "(STORY_LAYOUT 3.11).")
    d.note("the windsock on the bluff's lip, where the launch calls were read from")
    d.piece("ws_windsock", "windsock", 108.0, 792.0, (0.3, 0.3, 6.0), 0.0, settings={"limp": 0.1, "torn": True})
    d.write()


# ------------------------------------------------------------------------------------------------ 3.12 the Freight Gate
def freight():
    d = Doc("story_freight", "the Freight Gate's checkpoint, set back 50 m from the gate: the customs shed and the "
            "two inbound lorries never unloaded (STORY_LAYOUT 3.12). The booth and booms are the map's own.")
    d.note("the customs shed (stand-in for shed: two site cabins end to end)")
    d.piece("fg_customs_0", "site_cabin", 928.0, 79.0, (12.0, 6.0, 3.2), 90.0)
    d.piece("fg_customs_1", "site_cabin", 928.0, 92.5, (12.0, 6.0, 3.2), 90.0)
    d.note("the weighbridge in the inbound lane, and the two lorries pulled onto the verge for it, never unloaded")
    d.piece("fg_weighbridge", "weighbridge", 953.8, 60.0, (12.0, 3.6, 0.45), 90.0)
    d.piece("fg_lorry_0", "truck", 951.8, 84.0, (10.0, 2.5, 3.4), 90.0,
            settings={"kind": "flat", "load": "bags", "load_amt": 0.8})
    d.piece("fg_lorry_1", "truck", 952.0, 100.0, (10.0, 2.5, 3.4), 92.0,
            settings={"kind": "flat", "load": "bags", "load_amt": 0.6})
    d.write()


# ------------------------------------------------------------------------------------------------ 3.13 the Main Gate
def main_gate():
    d = Doc("story_main_gate", "the Main Gate, the staff entrance on the West Road: the gatehouse, the search bay, "
            "the pass rack and the watchtower (N6) (STORY_LAYOUT 3.13).")
    d.note("the gatehouse north of the road, inside the fence")
    d.piece("mg_gatehouse", "site_cabin", 21.0, 512.0, (7.0, 4.0, 3.0), 0.0)
    d.note("the search bay under its canopy south of the road, the visitor pass rack beside it")
    d.piece("mg_search_canopy", "bus_shelter", 40.0, 491.0, (6.0, 2.4, 3.0), 0.0)
    d.piece("mg_pass_rack", "notice_board", 22.0, 491.0, (1.6, 0.5, 2.0), 0.0)
    d.note("N6, the watchtower: the gate guard's cabin on legs, windows east and north only")
    d.piece("mg_watchtower", "watchtower", 38.0, 512.0, (3.0, 3.0, 8.6), 0.0,
            settings={"blind_sides": "sw", "windows": True, "lamp": True})
    d.write()


# ------------------------------------------------------------------------------------------------ 4 the small places
def small_west():
    d = Doc("story_small_west", "the small places of the west: the flat tyre, Datum Zero, the culvert squat, the "
            "camp tip, the dropped haul (STORY_LAYOUT 4: 1, 2, 3, 5, 6).")
    road = [(108, 500), (220, 514)]
    yaw = math.degrees(math.atan2(14, 112))
    d.note("1, the flat tyre: a water tanker on the verge with a wheel off; a hose to a row of jerrycans somebody "
           "filled and left (stand-in for the tanker: a fuel bowser)")
    p = (178.0, 500.0 + 14.0 * 70.0 / 112.0)
    tx, ty = side(p, yaw, -6.5)
    d.piece("p01_tanker", "fuel_bowser", tx, ty, (8.0, 2.5, 3.0), yaw, tilt=(0.0, 3.0))
    jx, jy = side((tx - 1.6, ty), yaw, -3.2)
    d.piece("p01_jerrycans", "jerrycan_row", jx, jy, (2.0, 0.4, 0.5), yaw, settings={"count": 8, "mixed": False})
    d.piece("p01_toolbox", "twistlock_bin", tx + 5.4, ty - 2.6, (0.8, 0.6, 0.5), yaw + 20.0)
    d.note("2, Datum Zero: the survey pillar the Line was staked from, in a ring of whitewashed stones, a rusted "
           "tripod beside it")
    d.piece("p02_pillar", "survey_pillar", 73.6, 624.0, (0.5, 0.5, 1.3), 0.0, settings={"witness_posts": True})
    for i, (x, y) in enumerate(ring_pts(75.0, 625.0, 3.2, 7, 10.0)[:-1]):
        d.piece("p02_stone_%d" % i, "rock", x, y, (0.9, 0.7, 0.45), 40.0 * i)
    d.piece("p02_tripod", "survey_tripod", 79.6, 627.5, (1.8, 1.8, 2.2), 20.0, settings={"kind": "level"})
    d.rule_note("3, the culvert squat: an Unlinked frame lives at the culvert's south mouth: a tarp, a dead fire, a "
                "stash")
    cluster(d, "p03_culvert_squat", (108.0, 489.0), 90.0, "squat",
            "An Unlinked frame lives under the West Road where it crosses the wash: a tarp, a dead fire, a stash.",
            P("tent", (2.4, 2.0, 1.4), kind="tarp", paint="olive", lean=False),
            parts=[P("drums", (0.6, 0.6, 0.53), (-1.0, -2.6), 0.0, id="dead_fire"),
                   P("crates", (1.1, 0.75, 0.83), (1.6, 1.3), 15.0, id="stash")],
            radius=4.0)
    d.rule_note("5, the camp tip: the camp's skip, burn barrels and a heap of bed frames, outside the fence and "
                "downwind")
    cluster(d, "p05_camp_tip", (128.0, 645.0), 10.0, "tip",
            "The camp's tip: a skip, burn barrels, a heap of bed frames, downwind of the fence.",
            P("skip", (4.0, 2.0, 1.75)),
            parts=[P("scrap_heap", (5.0, 3.5, 1.4), (-5.5, 1.0), 30.0, id="bed_frames", kind="scrap")],
            rings=[ring("drums", (0.6, 0.6, 0.53), (2, 3), (3.5, 5.5), (200, 340))],
            radius=8.0)
    d.note("6, the dropped haul: a salvager's handcart of stripped coils, a wheel gone; the frame that pulled it "
           "lies 20 m on, facing the Camp Hoist it never reached; the e-waste cage it carried lies beside it")
    d.piece("p06_cart", "handcart", 160.0, 438.0, (2.2, 1.1, 0.9), 262.0, tilt=(0.0, 12.0), settings={"load": False})
    d.piece("p06_coil_0", "cable_reel", 162.4, 439.6, (0.6, 1.0, 1.0), 30.0)
    d.piece("p06_coil_1", "cable_reel", 158.2, 441.0, (0.6, 0.9, 0.9), 75.0, tilt=(70.0, 0.0))
    d.piece("p06_frame", "frame_wreck", 157.6, 418.1, (1.9, 0.9, 0.5), 263.0, settings={"pose": "lying", "drift": 0.3})
    d.write()


def small_north():
    d = Doc("story_small_north", "the small places of the north: the batch plant, the pipe gang's trench, the "
            "fishing spot, the intake pump house, and the spoil bank's dozer (STORY_LAYOUT 4: 4, 7, 8, 9; 8).")
    d.note("4, the batch plant that poured the anchor: two cement silos, the aggregate bays, a mixer truck with its "
           "drum set solid (the inclined conveyor is left out: no piece)")
    d.piece("p04_silo_0", "tank", 345.0, 636.0, (3.4, 3.4, 9.0), 0.0, settings={"paint": "galv"})
    d.piece("p04_silo_1", "tank", 351.0, 636.0, (3.4, 3.4, 9.0), 0.0, settings={"paint": "galv"})
    for i, x in enumerate((342.0, 350.0, 358.0)):
        d.piece("p04_bay_wall_%d" % i, "jersey_barrier", x - 4.0, 616.0, (6.0, 0.62, 1.2), 90.0)
        d.piece("p04_aggregate_%d" % i, "scrap_heap", x, 615.5, (5.0, 4.0, 1.3), 10.0 * i, settings={"kind": "masonry"})
    d.piece("p04_bay_wall_3", "jersey_barrier", 362.0, 616.0, (6.0, 0.62, 1.2), 90.0)
    d.piece("p04_mixer", "truck", 358.0, 631.0, (9.0, 2.5, 3.6), 85.0, settings={"kind": "mixer", "colour": 3})
    d.note("the spoil bank's dozer, still on top where the last shift left it")
    d.piece("spoil_dozer", "plant_vehicle", 388.5, 652.0, (6.0, 3.2, 3.2), 92.0, settings={"kind": "dozer"})
    d.note("7, the pipe gang's trench: the water main dug up for a repair that stopped mid-shift: the excavator, "
           "pipe lengths, a welding set, tape along the cut (the trench itself is not cut yet)")
    d.piece("p07_excavator", "plant_vehicle", 359.0, 765.0, (8.0, 3.0, 3.5), 15.0,
            settings={"kind": "excavator", "jib_deg": 20.0})
    d.piece("p07_pipes", "pipes", 381.0, 765.0, (6.2, 1.8, 0.95), 2.0)
    d.piece("p07_welder", "genset", 392.0, 766.5, (1.6, 0.65, 0.95), 0.0)
    for i, (x, y, yaw) in enumerate(((388.6, 769.4, 30.0), (370.0, 767.6, 200.0))):
        d.piece("p07_hard_hat_%d" % i, "hard_hat", x, y, (0.3, 0.24, 0.15), yaw, settings={"colour": i})
    d.piece("p07_barrow", "wheelbarrow", 366.0, 768.4, (1.5, 0.65, 0.7), 340.0, settings={"load": "sand"})
    d.piece("p07_tape", "flag_line", 380.0, 772.0, (30.0, 0.3, 1.0), 0.0, collides=False,
            settings={"kind": "tape", "every_m": 3.0})
    d.note("8, the fishing spot: two camp chairs and a cool box on the reservoir's bank, the skiff pulled up beside "
           "them")
    d.piece("p08_chair_0", "camp_chair", 443.8, 827.4, (0.6, 0.6, 0.85), 300.0, settings={"colour": 0})
    d.piece("p08_chair_1", "camp_chair", 445.2, 826.0, (0.6, 0.6, 0.85), 330.0, settings={"colour": 2, "fallen": True})
    d.piece("p08_skiff", "lifeboat", 452.0, 831.0, (5.0, 2.0, 1.3), 10.0, settings={"tarp": False, "hang": "none"})
    d.piece("p08_coolbox", "twistlock_bin", 446.0, 829.0, (0.8, 0.5, 0.5), 30.0)
    d.note("the fishing party's pickup, left on the Shore Road's verge where the track down to the shore starts")
    d.piece("p08_pickup", "truck", 458.5, 789.8, PICKUP, -10.0, settings={"kind": "pickup", "colour": 2})
    d.note("9, the intake pump house: it pumps the reservoir to the plant; the cooling pipes start at its back wall "
           "(stand-in for shed: two site cabins), its pump on the bank")
    d.piece("p09_pumphouse_0", "site_cabin", 650.0, 826.0, (12.0, 6.6, 4.0), 0.0)
    d.piece("p09_pumphouse_1", "site_cabin", 662.0, 826.0, (12.0, 6.6, 4.0), 0.0)
    d.piece("p09_pump", "compressor", 656.0, 832.5, (3.0, 1.6, 1.45), 0.0)
    d.write()


QUEUE_ROAD = [(897, 330), (892, 560), (862, 590)]
# the Last Queue: (metres from (897, 330), kind, size); clumps with gaps, nose to tail, toward the Lamp House
QUEUE = [
    (12.0, "bus"), (26.0, "pickup"), (33.0, "van"),
    (78.0, "coach"), (92.0, "pickup"),
    (138.0, "van"), (145.0, "van"), (152.0, "pickup"),
    (196.0, "bus"), (210.0, "pickup"), (217.0, "van"), (231.0, "bus"), (245.0, "pickup"), (252.0, "van"),
]


def small_east():
    d = Doc("story_small_east", "the small places of the east: the Last Queue, Shore Gate, the Drift's pickup, the "
            "runaway wagon, the Stand (STORY_LAYOUT 4: 10, 11, 12, 13, 14).")
    d.note("10, the Last Queue: buses, vans and cars nose to tail in the Lamp Road's east lane on the night of the "
           "Hush, doors open, in clumps with gaps; the west lane stays clear (its route path)")
    for i, (s, kind) in enumerate(QUEUE):
        p, yaw = along(QUEUE_ROAD, s)
        x, y = side(p, yaw, -2.0)
        yaw += (i * 37 % 7) - 3.0
        if kind == "van":
            d.piece("p10_queue_%d" % i, "service_van", x, y, VAN, yaw)
        elif kind == "pickup" and i % 3 == 1:
            d.piece("p10_queue_%d" % i, "truck", x, y, PICKUP, yaw, settings={"kind": "pickup", "colour": i % 5})
        elif kind == "pickup":
            # a car, its doors open: they got out and walked on
            d.piece("p10_queue_%d" % i, "car", x, y, CAR, yaw,
                    settings={"kind": "sedan" if i % 2 else "hatch", "colour": i % 6, "doors_open": True})
        else:
            d.piece("p10_queue_%d" % i, "truck", x, y, BUS if kind == "bus" else COACH, yaw,
                    settings={"kind": kind, "colour": 2 if kind == "bus" else 4, "roof_bags": i % 2 == 0})
    d.note("11, Shore Gate: a security pickup nosed against the chained gate; someone tried the other way out")
    d.piece("p11_pickup", "truck", 979.0, 746.0, PICKUP, 2.0, settings={"kind": "pickup", "colour": 0})
    d.note("12, the Drift: a patrol pickup buried to its roof bar; dunes walking in from the west, and sand drifted "
           "against the flattened fence")
    for i, (x, y, size, yaw) in enumerate(((962.0, 437.0, (14.0, 10.0, 2.5), 0.0), (962.0, 409.0, (12.0, 9.0, 2.0), 12.0),
                                          (948.0, 424.0, (9.0, 7.0, 1.4), 350.0))):
        d.piece("p12_dune_%d" % i, "dune", x, y, size, yaw, settings={"kind": "barchan"})
    for i, y in enumerate((437.0, 412.0)):
        d.piece("p12_drift_%d" % i, "dune", 983.6, y, (8.0, 4.0, 1.6), 270.0, settings={"kind": "drift"})
    d.piece("p12_pickup", "truck", 980.0, 424.0, PICKUP, 95.0, z=-1.1, tilt=(4.0, -6.0),
            settings={"kind": "pickup", "colour": 0})
    d.note("13, the runaway wagon: a ballast wagon pushed through the buffers and off the rails' end; its pod "
           "burst: the track's end and its buffer stop knocked askew behind it, the ballast spilt ahead")
    d.piece("p13_track", "rail_track", 809.6, 496.5, (12.0, 3.0, 0.35), 14.0, settings={"overgrown": True})
    d.piece("p13_buffers", "buffer_stop", 816.6, 498.2, (2.4, 2.6, 1.5), 14.0, tilt=(0.0, 14.0))
    d.piece("p13_wagon", "rail_wagon", 831.0, 502.0, (9.0, 2.6, 2.4), 14.0,
            settings={"kind": "ballast", "derailed": 0.35, "colour": 2})
    d.piece("p13_ballast", "scrap_heap", 841.0, 509.0, (6.0, 4.0, 1.0), 30.0, settings={"kind": "masonry"})
    d.piece("p13_pod", "container", 846.0, 499.0, (6.06, 2.44, 2.59), 70.0, tilt=(12.0, 0.0),
            settings={"colour": 3, "snow_cap": False})
    d.note("14, the Stand: a cargo walker dead on its knees (stand-in: the hound wreck at its largest); facing it, "
           "five pods two frames dragged into a ring to fight from, their wrecks still behind it")
    d.piece("p14_walker", "machine_wreck", 925.0, 284.0, (3.0, 3.0, 1.8), 270.0,
            settings={"kind": "hound", "furrow_m": 4.0, "scorch_ring": True})
    for i, (a, yaw) in enumerate(((20.0, 110.0), (75.0, 165.0), (140.0, 40.0), (200.0, 105.0), (320.0, 60.0))):
        x, y = 925.0 + 7.0 * math.cos(math.radians(a)), 263.0 + 7.0 * math.sin(math.radians(a))
        d.piece("p14_pod_%d" % i, "container", x, y, (6.06, 2.44, 2.59), yaw, settings={"colour": 3, "snow_cap": False})
    d.piece("p14_frame_0", "frame_wreck", 924.0, 262.0, (1.9, 0.9, 0.5), 80.0, settings={"pose": "sitting"})
    d.piece("p14_frame_1", "frame_wreck", 927.5, 259.5, (1.9, 0.9, 0.5), 200.0, settings={"pose": "lying"})
    d.write()


def small_south():
    d = Doc("story_small_south", "the small places of the south and the town's edge: the low-loader, the salvage "
            "camp, the cordon, the bus that stopped, the allotments, the clubhouse (STORY_LAYOUT 4: 15, 16, 19, 20, "
            "21, 22).")
    d.note("15, the low-loader: a heavy transporter on flat tyres on the South Road's verge, half a climber car's "
           "wall section still on it, the escort van behind; the salvagers' gas cage where they cut")
    d.piece("p15_lowloader", "truck", 752.0, 106.0, (14.0, 2.6, 1.8), 180.0, tilt=(0.0, 2.0),
            settings={"kind": "lowloader"})
    d.piece("p15_wall_section", "container", 750.0, 106.0, (6.06, 2.44, 2.9), 180.0, z=1.2,
            settings={"colour": 6, "snow_cap": False})
    d.piece("p15_gas_cage", "gas_cage", 744.0, 101.0, (1.6, 0.9, 1.95), 180.0)
    d.piece("p15_escort", "service_van", 769.0, 106.0, VAN, 180.0)
    d.note("on the South Road's verge at the bend: the Pod Works' last skip of offcuts, left for a collection that "
           "never came")
    d.piece("p15_verge_skip", "skip", 640.0, 108.5, (4.0, 2.0, 1.75), 0.0)
    d.rule_note("16, the salvage camp: a Claimant crew's camp in the lee of the Pod Works, by the rail dock: tents, "
                "a tarp between two pods, a cutting bench, coils sorted in piles, two dead frames at the fire")
    cluster(d, "p16_salvage_camp", (668.0, 236.0), 90.0, "salvage_camp",
            "A Claimant salvage crew camped in the lee of the Pod Works: tents, a tarp between two pods, a cutting "
            "bench, coils in piles. The machines found them at the fire.",
            P("tent", (3.0, 2.4, 1.6), kind="tarp", paint="olive", lean=False),
            parts=[P("container", (6.06, 2.44, 2.59), (0.0, -3.2), 0.0, id="pod_west", colour=3, snow_cap=False),
                   P("container", (6.06, 2.44, 2.59), (0.0, 3.2), 0.0, id="pod_east", colour=3, snow_cap=False),
                   P("tent", (3.0, 2.4, 1.8), (-6.0, -6.0), 30.0, id="tent_0", kind="ridge", paint="olive"),
                   P("tent", (3.0, 2.4, 1.8), (-7.0, 1.0), 80.0, id="tent_1", kind="ridge", paint="yellow"),
                   P("crates", (2.2, 1.0, 0.9), (5.5, -4.5), 0.0, id="cutting_bench"),
                   P("cable_reel", (0.8, 1.2, 1.2), (6.0, 2.0), 0.0, id="coils_0"),
                   P("cable_reel", (0.8, 1.2, 1.2), (7.2, 3.6), 20.0, id="coils_1"),
                   P("lashing_cage", (2.0, 1.1, 1.5), (5.0, 6.5), 0.0, id="ewaste_cage"),
                   P("drums", (0.6, 0.6, 0.53), (-3.0, -1.5), 0.0, id="fire"),
                   P("camp_chair", (0.6, 0.6, 0.85), (-3.4, -3.2), 60.0, id="chair_0", fallen=True),
                   P("camp_chair", (0.6, 0.6, 0.85), (-1.4, -0.2), 200.0, id="chair_1", colour=1),
                   P("frame_wreck", (1.9, 0.9, 0.5), (-2.0, -5.6), 40.0, id="frame_0", pose="lying"),
                   P("frame_wreck", (1.9, 0.9, 0.5), (-4.4, 0.0), 120.0, id="frame_1", pose="sitting")],
            radius=11.0)
    d.note("19, the cordon: TOWN CLOSED. The Authority's checkpoint from the Parting, pushed to the verges: water "
           "barriers, a light tower, a tent, the sign, and a handcart of somebody's belongings tipped beside it")
    for i, y in enumerate((56.0, 58.4, 60.8)):
        d.piece("p19_barrier_w_%d" % i, "water_barrier", 283.0, y, (2.0, 0.55, 1.0), 90.0)
        d.piece("p19_barrier_e_%d" % i, "water_barrier", 299.0, y + 1.2, (2.0, 0.55, 1.0), 90.0)
    d.piece("p19_light", "light_tower", 303.0, 70.0, (3.0, 2.0, 8.0), 200.0)
    d.piece("p19_tent", "tent", 278.0, 66.0, (3.4, 2.6, 2.2), 90.0, settings={"kind": "ridge", "paint": "orange"})
    d.piece("p19_sign", "sign_board", 283.5, 51.0, (3.0, 0.3, 4.0), 90.0, settings={"kind": "direction"})
    d.piece("p19_handcart", "handcart", 301.0, 55.0, (1.9, 1.0, 0.9), 20.0, tilt=(0.0, 30.0), settings={"load": True})
    d.piece("p19_belongings", "luggage_pile", 302.5, 57.5, (2.0, 1.4, 0.5), 40.0,
            settings={"count": 6, "spill": 0.8, "layout": "heap"})
    d.note("20, the bus that stopped: an evacuation bus with its bonnet up, 140 m short of the Rim Road, bags on "
           "its roof, on the Low Road's verge")
    d.piece("p20_bus", "truck", 398.0, 88.0, BUS, 359.0, settings={"kind": "bus", "colour": 2, "roof_bags": True})
    d.note("21, the allotments: Spindle's garden plots, kerbed with low block walls (stand-in: jersey barriers at "
           "their lowest), the water tank on legs fed by the penstock, the plot-holders' shed")
    n = 0
    for j, y in enumerate((301.0, 311.0, 321.0)):
        for i, x in enumerate((112.0, 124.0, 136.0, 148.0)):
            if (i, j) in ((3, 0), (0, 2)):
                continue
            d.piece("p21_kerb_%d" % n, "jersey_barrier", x, y, (6.0 if (i + j) % 3 else 4.5, 0.4, 0.45), 0.0)
            n += 1
    d.piece("p21_tank", "tank", 160.0, 312.0, (2.4, 2.4, 4.2), 0.0, settings={"paint": "galv"})
    d.piece("p21_shade_0", "shade_net", 124.0, 306.0, (6.0, 4.0, 2.8), 0.0, settings={"bench": True})
    d.piece("p21_shade_1", "shade_net", 136.0, 316.0, (6.0, 4.0, 2.6), 0.0, settings={"torn": True, "bench": False})
    d.piece("p21_barrow", "wheelbarrow", 117.0, 306.5, (1.5, 0.65, 0.7), 30.0, settings={"load": "rubble", "rusty": True})

    d.piece("p21_shed", "site_cabin", 102.0, 314.0, (3.4, 2.4, 2.5), 90.0)
    d.note("22, the clubhouse: the pitch's hut, where the recovery crew working the Drop slept")
    d.piece("p22_clubhouse", "site_cabin", 108.0, 144.0, (12.0, 6.6, 3.0), 0.0)
    d.write()


# ------------------------------------------------------------------------------------------------ 3.7 Spindle
# layout.rs `spindle_lots`, `crushed_lots`, `spindle_blocks`: the same grid and rule (the plan's, make_story_plan.py)
RIBBON_FALL = ((425.0, 332.0), (95.0, 108.0))
CRUSH_M = 11.0
XS = [180, 208, 236, 264, 300, 328, 356, 384, 412]
YS = [110, 138, 166, 194, 222, 250, 278]
ENTERABLE = {(208, 166), (208, 194), (236, 138), (236, 222), (264, 138), (264, 222), (300, 166), (328, 166),
             (300, 194), (356, 222), (328, 110), (384, 250)}
RIM_RAMP_FEET = [(400, 290, 406, 330), (150, 360, 156, 400)]


def ribbon_fall_dist(x, y):
    (ax, ay), (bx, by) = RIBBON_FALL
    t = max(0.0, min(1.0, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / ((bx - ax) ** 2 + (by - ay) ** 2)))
    return math.hypot(x - (ax + t * (bx - ax)), y - (ay + t * (by - ay)))


def spindle_lots():
    out = []
    for x in XS:
        for y in YS:
            if 236 <= x <= 264 and 166 <= y <= 194 or x >= 400 and y >= 250:
                continue
            if any(q[0] < x + 20 and x - 2 < q[2] and q[1] < y + 16 and y - 2 < q[3] for q in RIM_RAMP_FEET):
                continue
            out.append((x, y))
    return out


def crushed_lots():
    return [(x, y) for x, y in spindle_lots() if (x, y) not in ENTERABLE and ribbon_fall_dist(x + 9, y + 7) < CRUSH_M]


def terraces():
    """The joined rows: (x, y) of each lot joined to its east neighbour."""
    lots, crushed = spindle_lots(), crushed_lots()
    out = []
    for x, y in lots:
        if (x, y) in crushed or (x, y) in ENTERABLE or x not in (180, 208, 328, 356, 384) or x + 28 == 236:
            continue
        if (x + 28, y) in lots and (x + 28, y) not in ENTERABLE and (x + 28, y) not in crushed:
            out.append((x, y))
    return out


def spindle():
    d = Doc("spindle", "Spindle, the company town under the Rim: Main Street's vans and lamps, the market square's "
            "board and crane, the terraces' bin stores, the bus depot's muster point and the crushed row "
            "(STORY_LAYOUT 3.7). The buildings and the terraces' joins are the map's own (layout.rs).")
    d.note("Main Street: vans parked at the east kerb, lamps on the east pavement (pole line D runs on the west)")
    for i, y in enumerate((126.0, 189.0, 248.0)):
        d.piece("sp_main_van_%d" % i, "service_van", 297.6, y, VAN, 90.0 + (i * 2 - 2))
    for i, y in enumerate(range(112, 330, 30)):
        d.piece("sp_main_lamp_%d" % i, "street_lamp", 298.6, float(y), (1.6, 0.5, 7.0), 180.0)
    d.note("the market square: the departure board, the recovery crew's crane with its jib over the ribbon")
    d.piece("sp_square_board", "sign_board", 259.0, 168.0, (2.4, 0.3, 2.4), 0.0, settings={"kind": "map_board"})
    d.piece("sp_square_crane", "plant_vehicle", 263.0, 196.0, (11.0, 3.0, 3.8), 80.0,
            settings={"kind": "mobile_crane", "jib_deg": 40.0})
    d.note("the terraces' bin stores, against the back walls on the alleys")
    for i, (x, y) in enumerate(terraces()):
        if i % 2:
            continue
        d.piece("sp_bins_%d" % i, "wheelie_bins", x + 23.0, y + 13.5 - 0.0 + 0.9, (2.3, 0.85, 1.25), 0.0)
    d.note("the crushed row: the lots Ribbon 4 fell across, rubble now, three skips left by the recovery crew. No two "
           "lots fell alike (DIRECTION_LOG 73): each has its own heaps over its footprint, a big one along the "
           "ribbon's line, smaller ones thrown off it, one spilt over the kerb, and what was in the rooms")
    fall = math.degrees(math.atan2(RIBBON_FALL[1][1] - RIBBON_FALL[0][1], RIBBON_FALL[1][0] - RIBBON_FALL[0][0]))
    for i, (x, y) in enumerate(crushed_lots()):
        r = random.Random(7300 + i)
        u = lambda a, b: round(r.uniform(a, b), 1)
        # the big heap, along the ribbon's line, somewhere in the lot's middle
        d.piece("sp_rubble_%d_a" % i, "scrap_heap", x + u(6.0, 11.0), y + u(5.5, 8.5), (u(10.0, 14.0), u(4.6, 6.0), u(1.7, 2.2)),
                fall + u(-18.0, 18.0), settings={"kind": "masonry"}, seed=7300 + i * 7)
        # two to four smaller ones over the rest of the footprint, each lying its own way
        for k in range(r.randint(2, 4)):
            d.piece("sp_rubble_%d_%s" % (i, "bcde"[k]), "scrap_heap", x + u(2.5, 15.5), y + u(2.5, 11.5),
                    (u(4.0, 8.0), u(2.6, 4.6), u(0.9, 1.7)), fall + u(-70.0, 70.0), settings={"kind": "masonry"},
                    seed=7300 + i * 7 + k + 1)
        # one spilt over the kerb, on the side the ribbon whipped to (clear of the street's middle)
        side = 1.0 if i < 3 else r.choice((-1.0, 1.0))  # (the first three lots' skips stand on their south kerb)
        d.piece("sp_rubble_%d_spill" % i, "scrap_heap", x + u(4.0, 14.0), y + (7.0 + side * u(7.6, 8.4)),
                (u(3.0, 5.0), u(2.0, 2.8), u(0.8, 1.2)), u(-25.0, 25.0), settings={"kind": "masonry"}, seed=7350 + i)
        # what was in the rooms, thrown clear at the heaps' edge
        d.piece("sp_rubble_%d_rooms" % i, "furniture_heap", x + u(2.0, 16.0), y + (7.0 - side * u(4.5, 6.0)),
                (u(2.4, 4.2), u(1.6, 2.4), u(1.0, 1.5)), u(0.0, 360.0),
                settings={"kind": r.choice(("mixed", "mattresses", "tables")), "lean": False}, seed=7380 + i)
        if i < 3:
            d.piece("sp_rubble_skip_%d" % i, "skip", x + 9.0, y - 4.0, (4.0, 2.0, 1.75), u(-8.0, 8.0))
    d.note("the bus depot: three buses still there, the folding table and the box of luggage tags, a row of cones: "
           "the evacuation's muster point")
    for i in range(3):
        d.piece("sp_depot_bus_%d" % i, "truck", 190.0 + 16.0 * i, 352.0, BUS, 0.0,
                settings={"kind": "bus", "colour": 2, "roof_bags": i == 1})
    d.piece("sp_depot_table", "crates", 236.0, 358.0, (1.8, 0.8, 0.83), 0.0)
    d.piece("sp_depot_tags", "crates", 238.4, 358.6, (1.1, 0.75, 0.83), 10.0)
    for i in range(3):
        d.piece("sp_depot_cones_%d" % i, "cones", 244.0 + 4.0 * i, 346.0, (2.2, 0.8, 0.75), 0.0)
    d.write()


# ------------------------------------------------------------------------------------------------ 3.10 the Crew Camp
def camp():
    d = Doc("camp", "the Crew Camp: the pad field's 32 empty pads west of the spine, the six stacked cabins at the "
            "south gate, the keep-alive crew's row, the fuel store (STORY_LAYOUT 3.10). The 24 cabins are the map's "
            "own (layout.rs `cabins`).")
    d.note("the pad field: 32 cabin pads where cabins were craned away, each a concrete footing, a capped water "
           "stub and a power post (stand-in for floor_marks: an asphalt ribbon)")
    n = 0
    for col in range(4):
        for row in range(4):
            for dy in (0.0, 9.0):
                x0, y0 = 160.0 + 15.0 * col, 580.0 + 26.0 * row + dy
                d.ribbon("camp_pad_%d" % n, "road_ribbon", [(x0, y0 + 1.65), (x0 + 6.0, y0 + 1.65)], 3.3,
                         {"surface": "asphalt", "ruts": False, "windrow": 0.0, "poles_every_m": 0.0},
                         step=6.0, round_corners=False)
                d.piece("camp_pad_%d_stub" % n, "hydrant", x0 + 6.4, y0 + 0.5, (0.35, 0.35, 0.53), 0.0)
                d.piece("camp_pad_%d_post" % n, "call_post", x0 + 6.6, y0 + 2.9, (0.3, 0.3, 2.0), 0.0,
                        settings={"lit": False})
                n += 1
    d.note("six cabins at the south gate, two on the flatbed and four stacked beside it, for a lorry that never came")
    d.piece("camp_flatbed", "truck", 208.0, 556.0, (10.0, 2.5, 3.0), 90.0, settings={"kind": "flat"})
    for i, y in enumerate((553.0, 559.2)):
        d.piece("camp_stacked_on_%d" % i, "site_cabin", 208.0, y, (6.0, 3.3, 2.9), 90.0, z=1.2)
        for k in range(2):
            d.piece("camp_stacked_%d_%d" % (i, k), "site_cabin", 201.5, y, (6.0, 3.3, 2.9), 90.0, z=2.9 * k)
    d.note("the keep-alive crew's row, nearest the canteen: plant pots at the doors, a string of lights")
    for i, x in enumerate((238.0, 253.0, 268.0)):
        d.piece("camp_pots_%d" % i, "planter", x, 671.2, (1.0, 0.5, 0.85), 0.0)
        d.piece("camp_chair_%d" % i, "camp_chair", x + 2.2, 670.6, (0.6, 0.6, 0.85), 260.0 + 15.0 * i,
                settings={"colour": i})

    d.piece("camp_bike", "bicycle", 260.5, 670.2, (1.8, 0.5, 1.05), 0.0, settings={"colour": 2})
    d.piece("camp_lights", "flag_line", 253.0, 673.5, (36.0, 0.3, 2.2), 0.0, collides=False,
            settings={"kind": "lamps", "every_m": 3.0})
    d.note("the fuel store and its genset in the south-east corner, fenced, as far from the dorms as the fence "
           "allows")
    store = [(274.0, 586.0), (274.0, 573.0), (289.0, 573.0), (289.0, 588.0), (278.0, 588.0)]
    for i, (a, b) in enumerate(zip(store, store[1:])):
        yaw = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
        d.piece("camp_fuel_fence_%d" % i, "fence_chain_link", (a[0] + b[0]) / 2, (a[1] + b[1]) / 2,
                (math.dist(a, b), 0.2, 2.0), yaw)
    d.piece("camp_fuel_tank", "tank", 283.0, 583.5, (4.0, 2.0, 2.0), 0.0, settings={"lying": True, "paint": "white"})
    d.piece("camp_jerrycans", "jerrycan_row", 278.5, 576.0, (1.6, 0.4, 0.5), 0.0, settings={"count": 6})
    d.piece("camp_genset", "genset", 282.0, 577.0, (3.2, 1.3, 1.9), 0.0)
    d.write()


# ------------------------------------------------------------------------------------------------ 3.4 the yards
def yards():
    d = Doc("yards", "the Marshalling Yards: the yard office with the shunter's fuel point and the four floodlight "
            "masts (STORY_LAYOUT 3.4). The tracks, wagons, pod stacks and gantry are the map's own.")
    d.note("the yard office on the north side (stand-in for shed: two site cabins), the shunter's fuel point by it")
    d.piece("yd_office_0", "site_cabin", 686.0, 555.0, (12.0, 6.6, 3.2), 0.0)
    d.piece("yd_office_1", "site_cabin", 698.0, 555.0, (12.0, 6.6, 3.2), 0.0)
    d.piece("yd_fuel_tank", "tank", 709.0, 556.0, (4.0, 2.2, 2.2), 90.0, settings={"lying": True, "paint": "white"})
    d.piece("yd_fuel_pump", "hose_cabinet", 709.0, 551.5, (1.0, 0.45, 1.75), 0.0)
    d.note("the four floodlight masts at the yard's corners")
    for i, (x, y) in enumerate(((604.0, 342.0), (816.0, 342.0), (604.0, 538.5), (816.0, 538.5))):
        d.piece("yd_floodlight_%d" % i, "light_tower", x, y, (3.6, 2.4, 15.0), 0.0)
    d.write()


# ------------------------------------------------------------------------------------------------ 8 the Rim's lifts
# the Rim's fallen blocks: (id, x, y, size, yaw), in groups under the face (the west run's talus is the biggest)
RIM_BLOCKS = [
    ("w0", 26.0, 384.5, 3.6, 2.6, 2.2, 20.0), ("w1", 30.5, 387.5, 2.0, 1.5, 1.2, 70.0),
    ("w2", 22.5, 388.0, 1.4, 1.1, 0.9, 140.0),
    ("w3", 72.0, 383.5, 4.6, 3.2, 2.8, 345.0), ("w4", 77.5, 386.0, 2.4, 1.8, 1.4, 40.0),
    ("w5", 68.0, 387.5, 1.6, 1.2, 1.0, 95.0),
    ("w6", 108.0, 386.0, 2.8, 2.0, 1.6, 10.0), ("w7", 112.0, 388.5, 1.5, 1.2, 0.9, 60.0),
    ("w8", 192.0, 385.5, 3.8, 2.8, 2.4, 30.0), ("w9", 197.0, 388.5, 2.0, 1.6, 1.2, 320.0),
    ("w10", 187.5, 389.0, 1.3, 1.0, 0.8, 10.0),
    ("w11", 268.0, 386.5, 3.0, 2.2, 1.8, 55.0), ("w12", 273.0, 389.5, 1.6, 1.3, 1.0, 5.0),
    ("p0", 450.5, 262.0, 2.6, 2.0, 1.6, 80.0), ("p1", 452.5, 258.5, 1.5, 1.2, 0.9, 20.0),
    ("p2", 450.0, 232.0, 3.2, 2.4, 2.0, 100.0), ("p3", 452.0, 228.0, 1.8, 1.4, 1.1, 30.0),
    ("s0", 486.0, 187.0, 3.4, 2.6, 2.2, 340.0), ("s1", 490.5, 189.5, 1.8, 1.4, 1.1, 50.0),
    ("s2", 508.0, 188.0, 2.4, 1.8, 1.5, 15.0),
    ("b0", 507.0, 141.0, 2.2, 1.7, 1.3, 35.0), ("b1", 509.5, 137.5, 1.4, 1.1, 0.9, 110.0),
    ("b2", 518.0, 96.0, 2.0, 1.5, 1.2, 330.0),
    ("t0", 318.0, 325.5, 1.5, 1.2, 0.9, 25.0), ("t1", 344.5, 326.0, 1.2, 1.0, 0.8, 70.0),
    ("t2", 386.0, 326.0, 1.4, 1.1, 0.9, 345.0),
]


def rim():
    d = Doc("story_rim", "the Rim's two lifts and the memorial (STORY_LAYOUT 4 no. 18, 8). The tracks, the Shift "
            "Incline's car (a mover) and the Camp Hoist's stuck car are the map's own; this is what stands round them.")
    d.note("the Shift Incline's winch house at the top on the Plaza, west of the track's head (stand-in: a site "
           "cabin; the kit's lift_incline is a cage hoist whose solid rails would fill the car's track)")
    d.piece("rim_incline_winch_house", "site_cabin", 394.5, 338.5, (6.0, 4.0, 3.2), 0.0)
    d.piece("rim_incline_winch_reel", "cable_reel", 398.6, 336.0, (1.2, 1.0, 1.2), 0.0)
    d.note("the waiting shelter at the bottom, east of the car's foot, where a shift queued for the car")
    d.piece("rim_incline_shelter", "bus_shelter", 409.5, 289.0, (4.2, 1.7, 2.65), 90.0)
    d.piece("rim_incline_bin", "litter_bin", 409.0, 285.5, (0.6, 0.6, 1.0), 0.0)
    d.note("the Camp Hoist's car, stuck two thirds of the way up for eleven years: its pallet of water drums still "
           "on the deck (a ledge to jet from)")
    hz = -14.0 + 14.0 * 0.667
    hy = 360.0 + 35.0 * 0.667
    d.piece("rim_hoist_drums_0", "drums", 154.5, hy + 1.3, (1.2, 1.2, 1.05), 0.0, z=hz, on_ground=False)
    d.piece("rim_hoist_drums_1", "drums", 154.5, hy + 2.7, (1.2, 1.2, 1.05), 0.0, z=hz, on_ground=False)
    d.note("N7, the rim hide: an Unlinked marksman's tarp behind the pushed-down rim fence, over the depot's yard and "
           "the street x 226-236 (the chair and the tin of casings are R12's, left out)")
    d.piece("rim_hide_tarp", "tent", 240.0, 408.0, (2.4, 2.0, 1.4), 180.0, settings={"kind": "tarp", "paint": "olive"})
    d.note("the Rim's fallen blocks (DIRECTION_LOG 74): what has come off the face lies at the talus's foot, the big "
           "blocks out on the flat where they rolled, the small ones on the slope; a few at the toe of the Rim Road's "
           "bank, small ones behind Spindle's back street")
    for id, x, y, sx, sy, sz, yaw in RIM_BLOCKS:
        # (each sunk a fifth into the scree: on the slope its downhill edge would hang in the air otherwise)
        d.piece("rim_block_" + id, "rock_bare", x, y, (sx, sy, sz), yaw, z=-0.2 * sz)
    d.write()


# ------------------------------------------------------------------------------------------------ 12 nature
# the open zones (`plumb_line.ron` terrain `open`), and the Camp Wash's bed where the scrub follows the water
OPEN_ZONES = [
    ("nat_west_flat", [(36, 412), (290, 412), (290, 486), (144, 486), (144, 744), (36, 744)], 31),
    ("nat_north_flat", [(410, 748), (670, 748), (640, 832), (384, 832)], 32),
    ("nat_east_strip", [(912, 330), (982, 330), (982, 730), (912, 730)], 33),
    ("nat_south_plateau", [(560, 22), (930, 22), (930, 100), (560, 100)], 34),
    ("nat_terrace_foot", [(310, 6), (520, 6), (520, 86), (310, 86)], 35),
]
WASH = [(92, 404), (136, 404), (136, 742), (92, 742)]
# K1-K5: where the Rim's strata break the surface, at the plateau's margins (STORY_LAYOUT 4)
OUTCROPS = [("k1", (66.0, 700.0), 20.0), ("k2", (58.0, 448.0), 75.0), ("k3", (945.0, 690.0), 160.0),
            ("k4", (822.0, 46.0), 105.0), ("k5", (953.0, 568.0), 10.0)]
AVOID = 'avoid: [Tags(["road"], 3.0), Routes(2.0), Pieces(2.0), Spawns(8.0), Extracts(4.0), Loot(1.5)]'


def nature():
    d = Doc("nature", "natural ground detail: stones, scrub, agave and grass under a metre in each open zone, the "
            "Camp Wash's scrub, and the five rock outcrops (STORY_LAYOUT 4 K1-K5, 12). No piece here is cover but "
            "the outcrops. The Drift's dunes are story_small_east's (12).")
    for id, outline, _ in OPEN_ZONES:
        d.area(id, outline, ["open"])
    d.area("nat_wash", WASH, ["open", "wash"])
    d.rule_note("stones and low scrub, in clumps and clearings (a mask), none of it taller than a crouching frame")
    for id, _, seed in OPEN_ZONES:
        d.rule('(id: "%s_stones", tool: "scatter", area: "%s", seed: %d, pieces: [(kit: "rock", size: ((0.9, 0.7, '
               '0.45), (1.6, 1.2, 0.8)))], spacing_m: 9.0, fill: 0.35, mask: (scale_m: 60.0, cut: 0.45), yaw: Random, '
               'align: Slope(max_deg: 12.0), %s)' % (id, id, seed, AVOID))
        d.rule('(id: "%s_scrub", tool: "scatter", area: "%s", seed: %d, pieces: [(kit: "grass", size: ((0.7, 0.7, '
               '0.35), (1.6, 1.6, 0.8))), (kit: "agave", size: ((0.75, 0.75, 0.55), (1.3, 1.3, 0.95)))], spacing_m: '
               '7.0, fill: 0.3, mask: (scale_m: 45.0, cut: 0.5), yaw: Random, %s)' % (id, id, seed + 100, AVOID))
    d.rule_note("the wash's bed holds what water there is: thicker scrub along it")
    d.rule('(id: "nat_wash_scrub", tool: "scatter", area: "nat_wash", seed: 40, pieces: [(kit: "grass", size: ((0.7, '
           '0.7, 0.35), (1.8, 1.8, 0.9))), (kit: "bush_round", size: ((0.9, 0.8, 0.65), (1.3, 1.2, 0.95))), (kit: '
           '"agave", size: ((0.75, 0.75, 0.55), (1.3, 1.3, 0.95)))], spacing_m: 5.0, fill: 0.45, mask: (scale_m: 30.0, '
           'cut: 0.35), yaw: Random, %s)' % AVOID)
    d.rule_note("K1-K5, the Rim's strata breaking the surface: a big tilted block, its fallen pieces, the scree round "
                "them (rock at its largest stands for boulder; they reach 1.8 m, not the layout's 2-4)")
    for i, (id, at, yaw) in enumerate(OUTCROPS):
        big = (3.6, 2.8, 1.8)
        cluster(d, "nat_outcrop_" + id, at, yaw, "outcrop",
                "the strata break the surface: the bedding dips one way, the blocks fall off its edge",
                P("rock", big),
                parts=[P("rock", (3.4, 2.6, 1.7), at=(3.2, 0.6), yaw=12, id="block_0"),
                       P("rock", (3.0, 2.4, 1.5), at=(-3.0, -0.8), yaw=-8, id="block_1"),
                       P("rock", (2.6, 2.0, 1.2), at=(0.8, 3.0), yaw=30, id="block_2"),
                       P("rock", (2.2, 1.8, 1.0), at=(5.8, -1.8), yaw=55, id="block_3")],
                rings=[ring("rock", (1.2, 0.9, 0.6), (5, 8), (5.0, 9.0), (-60.0, 120.0)),
                       ring("rock", (0.9, 0.7, 0.45), (4, 7), (7.0, 10.0), (0.0, 360.0))],
                radius=10.0, seed=50 + i)
    d.write()


# ------------------------------------------------------------------------------------------------ 9.3 loot
# the small places' loot (STORY_LAYOUT 4's contents, 9.3): the route loot moved into them. (id, x, y, z or None for
# the terrace's own floor, what: a container's choices or "ground" with its count, yaw). Written between the markers
# in ../loot.ron; the z of a spot on the relief is the ground's there (the loot tests say where it is not).
L1 = {"supply_crate": 2, "gang_box": 1, "none": 1}
SMALL_LOOT = [
    # 1 the flat tyre: the driver's toolbox and his bag, a jerrycan's worth
    ("p01_toolbox", 186.0, 498.6, None, {"gang_box": 2, "none": 1}, 0),
    ("p01_bag", 171.5, 500.0, None, {"backpack": 1, "duffel": 1, "none": 1}, 0),
    ("p01_ground", 175.0, 497.6, None, (1, 1), None),
    # 2 Datum Zero: the cache under the pillar's cap
    ("p02_cache", 75.0, 625.0, None, {"ammo_box": 1, "supply_crate": 1, "none": 1}, 0),
    # 3 the culvert squat: the stash
    # (the stash lies loose: the wash's floor is too uneven for a container's footprint)
    ("p03_stash", 106.0, 486.4, None, (1, 2), None),
    ("p03_ground_0", 106.2, 488.8, -1.8, (1, 1), None),
    # 4 the batch plant
    ("p04_gang_box", 340.0, 628.0, None, {"gang_box": 2, "none": 1}, 0),
    ("p04_crate", 364.0, 624.0, None, L1, 90),
    ("p04_ground_0", 348.0, 622.0, None, (1, 2), None),
    ("p04_ground_1", 353.0, 642.0, None, (1, 1), None),
    ("p04_ground_2", 341.0, 610.5, None, (1, 1), None),
    # 5 the camp tip
    ("p05_ground_0", 128.5, 648.6, None, (1, 1), None),
    ("p05_ground_1", 133.6, 646.2, None, (1, 2), None),
    # 6 the dropped haul: the cage off the cart, the dead frame's kit
    ("p06_cage", 162.8, 436.0, None, {"ewaste_cage": 1}, 0),
    ("p06_frame_kit", 159.4, 418.0, None, {"duffel": 1, "none": 1}, 90),
    # 7 the pipe gang's trench
    ("p07_gang_box", 386.0, 768.8, None, {"gang_box": 1, "none": 1}, 0),
    ("p07_ground", 372.0, 769.0, None, (1, 1), None),
    # 8 the fishing spot: the cool box
    ("p08_cooler", 447.8, 827.2, None, {"cooler": 1}, 0),
    # 9 the intake pump house (L2; its cell rack is one of the three L3 places): with the shore's duffel
    ("p09_cell_rack", 648.0, 821.4, None, {"cell_locker": 2, "tether_kit": 1}, 270),
    ("p09_crate", 656.0, 821.4, None, L1, 270),
    ("p09_med", 664.5, 821.4, None, {"med_case": 1}, 270),
    ("p09_duffel", 641.8, 824.0, None, {"duffel": 1, "none": 2}, 0),
    # 10 the Last Queue: four bags dropped at the doors, six loose, spread out
    ("p10_bag_0", 895.9, 356.0, None, {"duffel": 1, "backpack": 1, "none": 1}, 90),
    ("p10_bag_1", 894.6, 422.5, None, {"duffel": 1, "backpack": 1, "none": 1}, 90),
    ("p10_bag_2", 893.2, 481.0, None, {"duffel": 1, "backpack": 1, "none": 1}, 90),
    ("p10_bag_3", 891.8, 547.5, None, {"duffel": 1, "backpack": 1, "none": 1}, 90),
    ("p10_ground_0", 895.4, 344.0, None, (1, 1), None),
    ("p10_ground_1", 900.9, 363.0, None, (1, 1), None),
    ("p10_ground_2", 894.5, 410.0, None, (1, 2), None),
    ("p10_ground_3", 898.5, 470.0, None, (1, 1), None),
    ("p10_ground_4", 892.4, 528.0, None, (1, 1), None),
    ("p10_ground_5", 887.0, 566.0, None, (1, 2), None),
    # 11 Shore Gate: the security crew's ammo
    ("p11_ammo", 978.0, 743.2, None, {"ammo_box": 1}, 0),
    # 12 the Drift
    ("p12_ground", 972.0, 420.0, None, (1, 1), None),
    # 13 the runaway wagon: its pod
    ("p13_pod", 822.0, 498.0, None, {"climber_pod": 1, "none": 1}, 0),
    # 14 the Stand (L3): the two dead frames' kit, the weapon case
    ("p14_frame_kit_0", 925.4, 264.6, None, {"duffel": 1}, 0),
    ("p14_frame_kit_1", 928.0, 261.2, None, {"duffel": 1}, 0),
    ("p14_weapon", 922.6, 264.0, None, {"weapon_case": 1}, 90),
    # 15 the low-loader
    ("p15_crate", 757.0, 102.6, None, L1, 0),
    ("p15_ground_0", 762.5, 108.8, None, (1, 1), None),
    ("p15_ground_1", 748.0, 109.0, None, (1, 2), None),
    # 16 the salvage camp (L3): the cage, the frame cache, the crew's bag, the two dead frames' kit
    ("p16_cage", 659.0, 241.0, None, {"ewaste_cage": 1}, 90),
    ("p16_canister", 674.4, 241.5, None, {"frame_canister": 1}, 90),
    ("p16_duffel", 668.0, 240.2, None, {"duffel": 1}, 0),
    ("p16_frame_kit_0", 675.8, 236.5, None, {"duffel": 1, "none": 1}, 90),
    ("p16_frame_kit_1", 666.8, 233.8, None, {"duffel": 1, "none": 1}, 90),
    # 17 the Plaza stop
    ("p17_ground_0", 441.6, 317.0, None, (1, 1), None),
    ("p17_ground_1", 428.5, 315.5, None, (1, 1), None),
    # 18 the memorial: offerings at the rail
    ("p18_offering_0", 411.0, 332.8, None, (1, 1), None),
    ("p18_offering_1", 416.5, 332.8, None, (1, 1), None),
    # 19 the cordon
    ("p19_med", 279.0, 62.6, None, {"med_case": 1}, 0),
    ("p19_ground_0", 304.0, 59.6, None, (1, 2), None),
    ("p19_ground_1", 291.0, 66.0, None, (1, 1), None),
    # 20 the bus that stopped: the two bags thrown down off its roof
    ("p20_bag_0", 398.0, 85.6, None, {"duffel": 1, "none": 1}, 0),
    ("p20_bag_1", 392.5, 90.4, None, {"duffel": 1, "none": 1}, 0),
    # 21 the allotments (L1)
    ("p21_crate", 105.0, 314.0, None, L1, 90),
    ("p21_ground_0", 118.0, 306.0, None, (1, 1), None),
    ("p21_ground_1", 130.0, 316.0, None, (1, 1), None),
    ("p21_ground_2", 142.0, 306.0, None, (1, 1), None),
    # 22 the clubhouse
    ("p22_locker", 115.4, 144.0, None, {"locker": 1}, 0),
    ("p22_ground_0", 104.0, 138.8, None, (1, 1), None),
    ("p22_ground_1", 111.0, 149.2, None, (1, 1), None),
]
# the route spots the small places take over (9.3)
MOVED_LOOT = ["pl_west_backpack", "pl_shore_duffel"]
LOOT_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "loot.ron")
BEGIN = "        // THE SMALL PLACES (STORY_LAYOUT 4, 9.3; written by gen_story.py between these lines)"
END = "        // (the small places end)"


def loot(heights):
    s = open(LOOT_FILE, encoding="utf-8", newline="").read()
    nl = "\r\n" if "\r\n" in s else "\n"
    s = s.replace("\r\n", "\n")
    # the heights the file has now: a run without the dump (`$SKYFOOT_LOOT_HEIGHTS`) keeps them, so it can never
    # flatten the spots that lie on the relief
    old = {}
    if BEGIN in s:
        a, rest = s.split(BEGIN, 1)
        block, after = rest.split(END + "\n", 1)
        for m in re.finditer(r'\(id: "(pl_[^"]+)", position: \[[^,\]]+, [^,\]]+, ([^\]]+)\]', block):
            old[m.group(1)] = float(m.group(2))
        s = a.rstrip(" ") + after
    s = "\n".join(l for l in s.split("\n") if not any('(id: "%s",' % m in l for m in MOVED_LOOT))
    rows = [BEGIN]
    kept = 0
    for id, x, y, z, what, yaw in SMALL_LOOT:
        if z is None:
            z = heights.get("pl_" + id)
            if z is not None:
                # (the dump's trace ends 2 mm over the floor)
                z = round(z - 0.002, 2) + 0.0
            elif not heights and "pl_" + id in old:
                z = old["pl_" + id]
                kept += 1
            else:
                z = -14.0 if lower(x, y) else 0.0
        pos = "[%s, %s, %s]" % (f(float(x)), f(float(y)), f(float(z)))
        if isinstance(what, dict):
            ch = ", ".join('"%s": %d' % kv for kv in what.items())
            rows.append('        (id: "pl_%s", position: %s, yaw_deg: %d, loot_table: "", choices: {%s}),' % (
                id, pos, yaw, ch))
        else:
            rows.append('        (id: "pl_%s", position: %s, loot_table: "ground", count: (%d, %d), spread_m: 0.4),' % (
                id, pos, what[0], what[1]))
    rows.append(END)
    i = s.index("    ],\n    loot_groups")
    s = s[:i] + "\n".join(rows) + "\n" + s[i:]
    open(LOOT_FILE, "w", encoding="utf-8", newline="").write(s.replace("\n", nl))
    if not heights:
        print("gen_story.loot: no $SKYFOOT_LOOT_HEIGHTS dump, so %d small-place spots keep the heights loot.ron "
              "has (a new spot starts on its terrace's floor; run story_tests `dump_the_loot_heights` when the "
              "ground changes)" % kept)


# ------------------------------------------------------------------------------------------------ the check
FILL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "data", "new_maps", "plumb_line.ron")
SKIP_KITS = {"windsock", "frame_wreck", "pole_line", "fence_chain_link", "road_ribbon", "pipe_run", "flag_line", "culvert", "boom_barrier"}


def lower(x, y):
    return (y < 401 and x < 301) or (y < 331 and x < 461) or (y < 201 and x < 541)


def boxes():
    """The fill's colliding boxes (rotated rects: cx, cy, l, w, yaw, z0, z1), and the code's brushes from
    `$SKYFOOT_BRUSHES` if it is there (story_tests.rs `dump_the_solids`)."""
    out = []
    s = open(FILL, encoding="utf-8").read()
    for m in re.finditer(r'\(id: "(pl_[^"]+)", shape: "([a-z]+)", position: \[([^\]]+)\], dimensions_m: '
                         r'\[([^\]]+)\]([^\n]*)', s):
        pid, shape, p, dm, rest = m.groups()
        if "collides: false" in rest:
            continue
        x, y, z = map(float, p.split(","))
        l, w, h = map(float, dm.split(","))
        yaw = re.search(r"yaw_deg: (-?[0-9.]+)", rest)
        out.append((pid, x, y, l, w, float(yaw.group(1)) if yaw else 0.0, z, z + h))
    dump = os.environ.get("SKYFOOT_BRUSHES")
    if dump and os.path.exists(dump):
        for i, line in enumerate(open(dump)):
            x0, y0, z0, x1, y1, z1 = map(float, line.split())
            out.append(("brush_%d" % i, (x0 + x1) / 2, (y0 + y1) / 2, x1 - x0, y1 - y0, 0.0, z0, z1))
    return out


def inside_box(b, x, y):
    _, cx, cy, l, w, yaw, _, _ = b
    a = math.radians(yaw)
    dx, dy = x - cx, y - cy
    u, v = dx * math.cos(a) + dy * math.sin(a), -dx * math.sin(a) + dy * math.cos(a)
    return abs(u) < l / 2 and abs(v) < w / 2


def check():
    bs = boxes()
    bad = []
    for p in gen_dressing.PLACED:
        if not p["collides"] or p["kit"] in SKIP_KITS or not p["doc"].startswith(("story_", "spindle", "camp", "yards")):
            continue
        l, w, h = p["size"]
        g = (-14.0 if lower(p["x"], p["y"]) else 0.0) + p["z"] if p["on_ground"] else p["z"]
        a = math.radians(p["yaw"])
        pts = []
        for i in range(5):
            for j in range(5):
                u, v = (i / 4 - 0.5) * (l - 0.2), (j / 4 - 0.5) * (w - 0.2)
                pts.append((p["x"] + u * math.cos(a) - v * math.sin(a), p["y"] + u * math.sin(a) + v * math.cos(a)))
        r = math.hypot(l, w) / 2
        for b in bs:
            if b[7] < g + 0.3 or b[6] >= g + h or math.hypot(b[1] - p["x"], b[2] - p["y"]) > r + math.hypot(b[3], b[4]):
                continue
            if any(inside_box(b, *q) for q in pts):
                bad.append("%s (%s) in %s z %.1f..%.1f" % (p["id"], p["kit"], b[0], b[6], b[7]))
                break
    for line in bad:
        print("  INSIDE:", line)
    print("gen_story.check: %d story pieces inside the map's own solids" % len(bad))


def main():
    anchor()
    tower()
    podworks()
    plant()
    drop()
    visitor()
    weather()
    freight()
    main_gate()
    small_west()
    small_north()
    small_east()
    small_south()
    spindle()
    camp()
    yards()
    rim()
    nature()
    heights = {}
    if os.environ.get("SKYFOOT_LOOT_HEIGHTS") and os.path.exists(os.environ["SKYFOOT_LOOT_HEIGHTS"]):
        for line in open(os.environ["SKYFOOT_LOOT_HEIGHTS"]):
            k, v = line.split()
            heights[k] = float(v)
    loot(heights)
    check()
