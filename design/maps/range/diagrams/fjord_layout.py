"""Layout data for the FJORD RANGE (ice moon, polar night): design/maps/range/FJORD_RANGE.md, phase 1 plan.

Same frame and units as The Yard (layout_data.py): metres; X = east, Y = north (downrange), Z = up; origin = centre of
the main firing line (front edge of the bay benches), floor level. Bevy (x, y, z) = (X, Z, -Y).

Everything The Yard proved is imported unchanged from layout_data.py (the Ready Room, the deck and its 8 bays, the
Recoil Lab, the 32 m x 300 m field, the lane gear, the gallery and core line, the side-range drill geometry, the course
pieces). This file adds only what the fjord changes: the terrain (cliff, shore, tunnel), the sniper nest, the 400 m and
500 m lines in the tunnel, the side ranges, the random-spawn arena, the grenade yard, the floodlights and the sky.
Rectangles are (x0, y0, x1, y1). draw_fjord_layout.py draws only from this file.
"""
import math

import layout_data as Y

# --------------------------------------------------------------------------------------------
# 0. SITE, TERRAIN, SKY
# --------------------------------------------------------------------------------------------
SITE_BOUNDS = (-100.0, -105.0, 170.0, 525.0)        # incl. the tunnel; outdoor play ends at the cliff (y 308)
# Mountainside west of the site and the north cliff the tunnel is cut into (unplayable rock, a backdrop above 12 m).
ROCK = [(-140.0, -110.0), (-88.0, -110.0), (-88.0, 40.0), (-42.0, 92.0), (-28.0, 140.0), (-26.0, 308.0),
        (36.0, 308.0), (44.0, 330.0), (44.0, 560.0), (-140.0, 560.0)]
# The fjord (open water, a reset volume 1 m below the surface; shore ice along its edge).
WATER = [(175.0, -110.0), (160.0, -60.0), (157.0, 0.0), (153.0, 30.0), (134.0, 70.0), (86.0, 108.0),
         (46.0, 156.0), (32.0, 210.0), (29.0, 300.0), (36.0, 308.0), (44.0, 330.0), (44.0, 560.0),
         (260.0, 560.0), (260.0, -110.0)]
SHORE_ICE_W = 6.0                                     # band of shore ice inside the water line
CLIFF_HEIGHT = (60.0, 140.0)                          # at the tunnel portal / at the west mountainside
TUNNEL = (-9.0, 308.0, 9.0, 512.0)                    # 18 m wide, 8 m high, lit; backstop wall at y 512
TUNNEL_HEIGHT = 8.0
TUNNEL_LINES = [400, 500]
# Sky directions: azimuth clockwise from north (+Y), elevation above the horizon, angular diameter.
PLANET = {"azimuth_deg": 45.0, "elevation_deg": 15.0, "diameter_deg": 32.0}      # over the fjord mouth, gibbous
SUNS = {"azimuth_deg": 190.0, "elevation_deg": -7.0}                             # below the S horizon (polar night)
MOONS = {"range_moon": (300.0, 28.0, 3.0), "ocean_moon": (110.0, 38.0, 4.0), "desert_moon": (172.0, 24.0, 3.5)}
AURORA_ARC = (300.0, 80.0)                            # NW over N to E, elevation 20-60 deg

# --------------------------------------------------------------------------------------------
# 1. HQ AND READY ROOM (The Yard's Ready Room, unchanged inside an HQ shell)
# --------------------------------------------------------------------------------------------
READY_ROOM = Y.READY_ROOM
SPAWNS = Y.SPAWNS
OPS_TABLE = Y.OPS_TABLE                               # becomes a holo map table (the range as a hologram)
HQ_BLOCK = (-24.0, -60.0, 30.0, -10.0)                # cream-panel shell; only the Ready Room and halls are interior
WEST_HALL = (-24.0, -20.0, -18.0, -15.0)              # The Yard's aim corridor: Ready Room W door -> west concourse
EAST_HALL = (18.0, -20.0, 30.0, -15.0)                # Ready Room E door -> arena stand, course path
LANDING_PAD = (0.0, -82.0, 13.0)                      # drop-pod pad behind the HQ (centre x, y, radius); visual only

# --------------------------------------------------------------------------------------------
# 2. MAIN RANGE: deck, 8 bays, Recoil Lab, sniper nest (deck and lab unchanged from The Yard)
# --------------------------------------------------------------------------------------------
DECK = Y.DECK
DECK_ROOF = Y.DECK_ROOF
BAYS = Y.BAYS
RANGE_CONTROL = Y.RANGE_CONTROL
RECOIL_LAB = (22.0, 0.0, 30.0, 29.0)
RECOIL_BAYS = Y.RECOIL_BAYS
SNIPER_NEST = (-20.0, -10.0, -6.0, 2.0)               # on the deck roof, top z 4.6; open air, low parapet 0.9 m
SNIPER_NEST_Z = 4.6
NEST_SPOTS = [(-14.75, 1.2), (-11.25, 1.2), (-7.75, 1.2), (-4.25, 1.2)]   # N1-N4 over bays B2-B5 (each sees the tunnel)
NEST_STAIR = (-20.0, -10.0, -14.0, -7.5)              # switchback stair in the deck's west end (also a jet hop)

FIELD = Y.FIELD
BERM_W = Y.BERM_W
BERM_E = Y.BERM_E
BERM_HEIGHT = Y.BERM_HEIGHT                           # 4 m, snow-capped
DISTANCE_LINES = Y.DISTANCE_LINES
LANE_LINES_TO = 100.0                                 # holo lane lines between the 8 lanes, out to 100 m (AR mode)
LANE_LINE_X = [-14.0 + Y.BAY_WIDTH * k for k in range(9)]
# The Yard's 300 m line stood in front of the portal; it moves to the flanks so the tunnel's window (|x| < 9) is clear.
LINE_300 = [("dummy", -12.0, 300.0, "H T4 Bulwark [H,T,A,L]"), ("dummy", 12.0, 300.0, "L T1 Phase [T]"),
            ("plate", -14.5, 300.0, "P75"), ("plate", -10.0, 300.0, "SIL"), ("plate", 10.0, 300.0, "SIL"),
            ("plate", 14.5, 300.0, "P100")]
TUNNEL_TARGETS = [("dummy", -3.0, 400.0, "M T3 Volt [H,T]"), ("plate", 3.0, 400.0, "SIL"),
                  ("plate", -6.0, 400.0, "P75"),
                  ("dummy", 0.0, 500.0, "H T4 Bulwark [H,T,A,L]"), ("plate", -4.5, 500.0, "P100"),
                  ("plate", 4.5, 500.0, "SIL")]
LONG_TARGETS = [t for t in Y.LONG_TARGETS if t[2] < 300.0] + LINE_300 + TUNNEL_TARGETS
# Floodlight masts on the berm tops (12 m tall, one wide spot each, warm white) and in the tunnel (ceiling strips).
FLOOD_MASTS = [(x, y) for y in (25.0, 75.0, 125.0, 175.0, 225.0, 275.0) for x in (-19.0, 19.0)]
FLOOD_MAST_H = 12.0

# --------------------------------------------------------------------------------------------
# 3. SIDE RANGES (the Aim Lab drills): 4 open-air walled ranges off the west concourse
# --------------------------------------------------------------------------------------------
# As built (DIRECTION_LOG 36: indoor rooms): the side hall (-76, -18)-(-24, 22), 6 m, roofed: a corridor along the south
# and four rooms north of it, each door 4 m wide from the corridor.
WEST_CONCOURSE = (-76.0, -18.0, -24.0, -13.0)         # the side hall's corridor
DECK_LINK_W = (-24.5, -17.5, -23.5, -13.5)            # the hall's east door to the HQ's west hall
SIDE_RANGE_W = 12.0                                   # two 6 m booths (A/B) per range, glass divider
SIDE_YARD_Y = (-13.0, 20.0)                           # each room, from the corridor wall to its backdrop
SIDE_WALL_H = 6.0                                     # full height, roofed
SIDE_BACKDROP = (20.0, 21.8, 6.0)                     # y0, y1, height: the dark holo backdrop wall
SIDE_PAD_Y = Y.AIM_PAD_Y                              # -10, as The Yard
SIDE_DRILLS = ["GRIDSHOT", "FLICK", "TRACKING", "REACTION"]     # defaults west -> east; any drill runs in any range
SIDE_RANGES = [{"id": f"S{i + 1}", "drill": d, "x0": -72.0 + SIDE_RANGE_W * i, "x1": -60.0 + SIDE_RANGE_W * i,
                "booths": {"A": -69.0 + SIDE_RANGE_W * i, "B": -63.0 + SIDE_RANGE_W * i}}
               for i, d in enumerate(SIDE_DRILLS)]
GRID, TRACK, REACT, PRECISION = Y.GRID, Y.TRACK, Y.REACT, Y.PRECISION   # drill geometry kept from The Yard

# --------------------------------------------------------------------------------------------
# 4. ARENA: the random-spawn round (bots pop up across a field at varied distances)
# --------------------------------------------------------------------------------------------
ARENA = (30.0, 0.0, 76.0, 60.0)                       # 46 x 60 m floor, 3 m side walls
ARENA_BACKSTOP = (30.0, 60.0, 76.0, 66.0)             # 6 m snow berm
ARENA_STAND = (41.0, -12.0, 65.0, 0.0)                # raised 1.5 m, roofed (5.5 m), faces N
ARENA_STAND_Z = 1.5
ARENA_SPOTS = {"main": (53.0, -1.0), "left": (47.0, -1.0), "right": (59.0, -1.0)}
DECK_LINK_E = (30.0, -10.0, 41.0, -6.0)               # covered bridge from the deck's east end
# Pop-up pads (hatches): (x, y, z). Bands by distance from the main spot: close 8-16 m, mid 16-32 m, far 32-56 m.
ARENA_PADS = {
    "close": [(46.0, 6.0, 0), (51.0, 9.0, 0), (58.0, 7.0, 0), (61.0, 10.0, 0), (43.0, 12.0, 0), (55.0, 13.0, 0)],
    "mid": [(36.0, 18.0, 0), (44.0, 22.0, 0), (50.0, 26.0, 0), (58.0, 21.0, 0), (66.0, 17.0, 0), (62.0, 28.0, 0),
            (71.0, 24.0, 0)],
    "far": [(34.0, 40.0, 0), (42.0, 36.0, 0), (50.0, 46.0, 0), (58.0, 38.0, 0), (66.0, 44.0, 0), (73.0, 36.0, 0),
            (46.0, 53.0, 0), (60.0, 54.0, 0)],
    "high": [(65.5, 30.0, 2.5), (68.5, 30.0, 2.5), (37.0, 46.0, 5.0)],
}
ARENA_PLATFORM = (64.0, 28.0, 70.0, 32.0, 2.5)        # x0, y0, x1, y1, top z
ARENA_TOWER = (35.0, 44.0, 39.0, 48.0, 5.0)
ARENA_COVER = [(38.0, 14.0, 42.0, 15.0), (52.0, 17.0, 56.0, 18.0), (62.0, 13.0, 63.0, 17.0),
               (44.0, 30.0, 49.0, 31.0), (68.0, 21.0, 72.0, 22.0), (54.0, 33.0, 55.0, 37.0),
               (40.0, 42.0, 44.0, 43.0), (63.0, 48.0, 68.0, 49.0), (31.5, 26.0, 34.5, 27.0)]   # 1.2 m walls, crates
HOLO_SCOREBOARD = (41.0, 63.7, 65.0, 64.3)            # 24 m wide, floating z 7-15 above the backstop
HOLO_SCOREBOARD_Z = (7.0, 15.0)

# --------------------------------------------------------------------------------------------
# 5. GRENADE YARD (south-west, against the cliff)
# --------------------------------------------------------------------------------------------
GRENADE_YARD = (-80.0, -66.0, -28.0, -22.0)           # 52 x 44 m, 3 m walls on the open sides
THROW_DECK = (-36.0, -66.0, -28.0, -22.0)             # throwing platform along the east side; throws go W
THROW_SPOTS = {"T1 launcher": (-32.0, -63.0, 0.0), "T2 pitch": (-32.0, -54.0, 0.0),
               "T3 kill house": (-32.0, -44.0, 0.0), "T4 lob wall": (-32.0, -34.0, 0.0),
               "T5 balcony": (-32.0, -26.0, 3.5)}
BALCONY = (-36.0, -30.0, -28.0, -22.0, 3.5)
THROW_RINGS = [5, 10, 15, 20, 30, 40]                 # holo distance arcs from T2 (tap lob ~5, quick ~15, full ~30)
LAUNCHER_LANE = (-80.0, -66.0, -36.0, -62.0)          # UGL-40 / GL-6 plates at 15 / 30 / 45 m
LAUNCHER_PLATES = [(-47.0, -64.0), (-62.0, -64.0), (-77.0, -64.0)]
BLAST_PIT = (-56.0, -52.0)                            # centre; rings below (throwables.ron)
BLAST_RINGS = {"full 0.9": 0.9, "molotov 3.0": 3.0, "blast 4.5": 4.5, "smoke 7.5": 7.5}
BLAST_DUMMIES = [(-55.0, -52.0), (-56.0, -49.5), (-60.5, -52.0), (-56.0, -56.5), (-51.5, -52.0)]
KILL_HOUSE = (-66.0, -42.0, -50.0, -32.0)             # 16 x 10 m, walls 3.2 m; open-top (as built: both rooms)
KILL_HOUSE_SPLIT_X = -58.0
KILL_HOUSE_OPENINGS = [("door", (-50.0, -40.4, -50.0, -39.2)), ("window", (-50.0, -35.6, -50.0, -34.4)),
                       ("door", (-62.6, -42.0, -61.4, -42.0)), ("window", (-55.6, -32.0, -54.4, -32.0)),
                       ("door", (-58.0, -37.6, -58.0, -36.4))]
KILL_HOUSE_DUMMIES = [(-53.0, -38.5), (-55.5, -34.5), (-62.0, -39.0), (-63.5, -34.5)]
LOB_WALL = (-46.0, -30.0, -45.4, -22.0, 3.0)
LOB_DUMMIES = [(-49.0, -27.5), (-49.0, -24.0)]
GRENADE_PATH = (-36.0, -22.0, -32.0, -18.0)           # concourse south door -> the yard's NE corner

# --------------------------------------------------------------------------------------------
# 6. MOVEMENT COURSE (The Yard's course, whole, moved 50 m east onto the shore; the jet-gap pit is a water inlet)
# --------------------------------------------------------------------------------------------
COURSE_DX = 50.0


def _sx(r):
    return (r[0] + COURSE_DX, r[1], r[2] + COURSE_DX, r[3])


COURSE_AREA = _sx(Y.COURSE_AREA)
COURSE = [(n, _sx(r), z0, z1, note.replace("pit", "water inlet").replace("(70, 16)", "(120, 16)"))
          for n, r, z0, z1, note in Y.COURSE]
MANTLE_WALLS = [(n, _sx(r), h) for n, r, h in Y.MANTLE_WALLS]
SLIDE_GATE = (Y.SLIDE_GATE[0], _sx(Y.SLIDE_GATE[1]), Y.SLIDE_GATE[2])
FINAL_BOX = (Y.FINAL_BOX[0], _sx(Y.FINAL_BOX[1]), Y.FINAL_BOX[2])
START_GRID = _sx(Y.START_GRID)
START_SPOTS = [(x + COURSE_DX, y) for x, y in Y.START_SPOTS]
ZIPLINE = tuple((x + COURSE_DX, y, z) for x, y, z in Y.ZIPLINE)
CHECKPOINTS = {k: _sx(v) for k, v in Y.CHECKPOINTS.items()}
COURSE_PATH = [(30.0, -20.0, 86.0, -15.0), (82.0, -50.0, 86.0, -15.0)]   # east hall -> start grid
WATER_OPTION = {"zip_to_floe": ((141.0, 16.0, 8.5), (166.0, 50.0, 2.0)), "floe": (162.0, 46.0, 170.0, 54.0)}


def zipline_length():
    (x0, y0, z0), (x1, y1, z1) = ZIPLINE
    return math.dist((x0, y0, z0), (x1, y1, z1))


# --------------------------------------------------------------------------------------------
# 7. WALKING DISTANCES (straight-line along the paths, metres) and lights
# --------------------------------------------------------------------------------------------
SPRINT = 7.0
ROUTES = {  # along the doors and halls
    "spawn -> bay B4": 35.0,
    "spawn -> side range pads": (40.0, 80.0),
    "spawn -> grenade throw deck": (55.0, 85.0),
    "spawn -> arena stand (east hall)": 65.0,
    "spawn -> course start": 130.0,
    "spawn -> sniper nest (stair)": 60.0,
}
LIGHTS = {  # punctual lights (none cast shadows; the planet-shine directional is the only shadow caster)
    "field flood masts (spot)": 12, "tunnel (spot, 400/500 m lines)": 4, "deck bay downlights (spot)": 8,
    "arena corner floods (spot)": 4, "grenade yard floods (spot)": 3, "kill house (point)": 2,
    "course (spot)": 6, "Ready Room (point)": 4, "side range pads (point)": 4,
}
