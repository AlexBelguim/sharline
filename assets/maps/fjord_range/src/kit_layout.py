"""The fjord range's layout numbers for the art kit (design frame: x east, y north, z up, metres). They mirror
game/crates/vetf_sim/src/maps/fjord_range.rs; the collision itself comes from brushes.json (export_brushes), these only
place what the brushes do not say (the cliffs' art, the facades' styles, signs, paths).
"""
import math

SITE = (-100.0, -105.0, 170.0, 520.0)
GROUND_BOTTOM = -3.5
WATER_Z = -0.3

# (y, x) polylines, as fjord_range.rs
WEST_CLIFF = [(-105.0, -88.0), (40.0, -88.0), (92.0, -42.0), (140.0, -28.0), (300.0, -26.0), (520.0, -26.0)]
SHORE = [(-105.0, 158.0), (0.0, 157.0), (30.0, 153.0), (70.0, 134.0), (108.0, 86.0), (156.0, 46.0), (210.0, 32.0),
         (300.0, 29.0), (308.0, 44.0), (520.0, 44.0)]
CLIFF_Y = 308.0
CLIFF_EAST = 44.0
TUNNEL = (-9.0, 308.0, 9.0, 512.0)
TUNNEL_H = 8.0
TUNNEL_LINES = (400.0, 500.0)

READY_ROOM = (-18.0, -40.0, 18.0, -10.0)
READY_ROOM_H = 6.0
HQ = (-24.0, -60.0, 30.0, -10.0)
HQ_H = 8.0
HALL_Y = (-20.0, -15.0)
LANDING_PAD = (-13.0, -95.0, 13.0, -69.0)

DECK = (-20.0, -10.0, 30.0, 0.0)
DECK_ROOF = (-20.3, -10.2, 30.0, 2.0)
DECK_ROOF_Z = 4.0
ROOF_T = 0.3
BAY_COUNT = 8
BAY_WIDTH = 3.5
BAY_X0 = -14.0
RECOIL_LAB = (22.0, 0.0, 30.0, 29.0)
NEST_FLOOR = 4.3
NEST_RAMP = (-17.6, -9.8, -15.6, -0.5)

BERM_W = (-22.0, 0.0, -16.0, 305.0)
BERM_E = (16.0, 0.0, 22.0, 305.0)
DISTANCE_LINES = (10.0, 25.0, 50.0, 100.0, 150.0, 200.0, 250.0, 300.0)
FLOOD_Y = (25.0, 75.0, 125.0, 175.0, 225.0, 275.0)
FLOOD_X = (-19.0, 19.0)
FLOOD_TOP = 12.0

SIDE_HALL = (-76.0, -18.0, -24.0, 22.0)
SIDE_HALL_H = 6.0
SIDE_CORRIDOR_Y1 = -13.0
SIDE_ROOM_X0 = -72.0
SIDE_ROOM_W = 12.0
SIDE_PAD_Y = -10.0
SIDE_BACKDROP = (20.0, 21.8)

ARENA = (30.0, 0.0, 76.0, 60.0)
ARENA_STAND = (41.0, -12.0, 65.0, 0.0)
ARENA_STAND_Z = 1.5
ARENA_STAND_ROOF_Z = 5.5
SCOREBOARD = (53.0, 64.0, 11.0, 24.0, 8.0)  # centre x, y, z, width, height

GRENADE_YARD = (-80.0, -66.0, -28.0, -22.0)
THROW_DECK = (-36.0, -66.0, -28.0, -22.0)
KILL_HOUSE = (-66.0, -42.0, -50.0, -32.0)
BLAST_PIT = (-56.0, -52.0)
THROW_T2 = (-32.0, -54.0)
GRENADE_PATH = (-36.0, -22.0, -32.0, -18.0)

COURSE_ZONE = (80.0, -55.0, 150.0, 25.0)
COURSE_PATH = [(30.0, -20.0, 86.0, -15.0), (82.0, -50.0, 86.0, -15.0)]
INLET = (128.0, 12.0, 138.0, 20.0)
ICE = [(148.0, -60.0, 152.0, 20.0), (20.0, -78.0, 32.0, -68.0), (80.0, 30.0, 94.0, 42.0)]

# interiors (x0, y0, x1, y1, z1): a face looking into one of these is dressed as an interior
INTERIORS = [
    (READY_ROOM[0], READY_ROOM[1], READY_ROOM[2], READY_ROOM[3], READY_ROOM_H),
    (HQ[0], HALL_Y[0], HQ[2], HALL_Y[1], 3.0),
    (SIDE_HALL[0], SIDE_HALL[1], SIDE_HALL[2], SIDE_HALL[3], SIDE_HALL_H),
    (DECK[0], DECK[1], DECK[2], DECK[3], DECK_ROOF_Z),
    (RECOIL_LAB[0], RECOIL_LAB[1], RECOIL_LAB[2], RECOIL_LAB[3], DECK_ROOF_Z),
]
# areas whose snow stays flat (lines and rings are painted on them; people stand and shoot there)
FLAT_ZONES = [(-16.0, 0.0, 16.0, 308.0), (30.0, 0.0, 76.3, 66.0), GRENADE_YARD, COURSE_ZONE, (-14.0, -97.0, 14.0, -67.0),
              (-26.0, 300.0, 30.0, 308.0)]


def inside(x, y, r, pad=0.0):
    return r[0] - pad <= x <= r[2] + pad and r[1] - pad <= y <= r[3] + pad


def line_x(line, y):
    """x of a (y, x) polyline at y (clamped at its ends)."""
    if y <= line[0][0]:
        return line[0][1]
    for (ya, xa), (yb, xb) in zip(line, line[1:]):
        if y <= yb:
            t = (y - ya) / (yb - ya) if yb > ya else 0.0
            return xa + (xb - xa) * t
    return line[-1][1]


# The art's cliff foot (x, y), one directed polyline with the rock on its LEFT: the west cliff from far south of the
# site (it runs on past the site's south edge and fades into the hills) north to the north face, east along it (the
# tunnel's portal in it) to the fjord, then north along the east face over the water.
def cliff_foot():
    south = [(-150.0, -300.0), (-122.0, -230.0), (-100.0, -170.0), (-90.0, -125.0)]
    west = [(x, y) for (y, x) in WEST_CLIFF if y <= CLIFF_Y]
    pts = south + west
    if pts[-1][1] < CLIFF_Y:
        pts.append((line_x(WEST_CLIFF, CLIFF_Y), CLIFF_Y))
    pts += [(CLIFF_EAST, CLIFF_Y), (CLIFF_EAST, 520.0), (52.0, 640.0), (75.0, 780.0), (110.0, 900.0)]
    return pts


def resample(pts, step):
    """Points every ~`step` metres along a polyline (its corners kept), with their along-distance s."""
    out = [(pts[0][0], pts[0][1], 0.0)]
    s = 0.0
    for (xa, ya), (xb, yb) in zip(pts, pts[1:]):
        length = math.hypot(xb - xa, yb - ya)
        n = max(1, int(round(length / step)))
        for k in range(1, n + 1):
            t = k / n
            out.append((xa + (xb - xa) * t, ya + (yb - ya) * t, s + length * t))
        s += length
    return out
