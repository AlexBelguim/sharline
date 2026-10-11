"""The real-world reading of the user's outline, the strip axis, the proposed cut bands and landmark points.

Shared by measure.py and the map renderers. Local frame (metres, x east, y north, origin town hall).
"""
import numpy as np

# The area the user outlined, as read from their description (rail on the north, the old Leie arm / border on the
# south, the Parkbegraafplaats on the west, just past the station on the east).
STUDY = np.array([
    (-1745, -300), (-1730, -125),                                    # west edge (Komen / Comines border road)
    (-1500, 25), (-1200, 158), (-1000, 248), (-800, 330), (-600, 393), (-400, 430), (-250, 440), (0, 432),
    (150, 428), (360, 468), (450, 490),                             # north: the railway, to past the station
    (470, 300), (455, 120), (445, 20),                              # east: Speiestraat / Leiekaai end
    (283, -70), (148, -125), (0, -190), (-170, -255), (-276, -305),  # south bank of the Leie (canal) to the old arm
    (-385, -503), (-413, -634), (-459, -745), (-559, -854), (-701, -910), (-793, -907), (-1024, -812),
    (-1136, -743), (-1218, -698), (-1234, -723), (-1222, -791), (-1254, -811), (-1330, -807), (-1401, -766),
    (-1502, -666), (-1610, -582), (-1665, -535), (-1738, -478),     # the border along the old arm (Balokken)
], float)

# ----------------------------------------------------------------------------------------------- the play boundary
# The user's answer (DIRECTION_LOG 26): crop the top. The old cemetery (Oude Stedelijke Begraafplaats, on
# Komenstraat by the rail) is out; the edge runs along the top of the new cemetery (the Parkbegraafplaats) and from
# there along a good road to the station. The road chosen: Hansbekestraat (it starts at the cemetery's north-east
# corner) -> Barrierestraat (one block) -> Komenstraat (the main road west) -> the Lege Kruise roundabout ->
# Duivenstraat -> Steenakker (keeping the chapel block on the square's north side) -> Molenstraat -> the station.
# Each edge road stays playable: the boundary runs `off` metres beyond its centreline (its far kerb / far facades,
# which become the visible edge). Centrelines are the OSM ways, in order.
EDGE = [
    # (name, offset outward in m, centreline points)
    ('Parkbegraafplaats (new cemetery), its top', 0.0,
     [(-1745, -300), (-1740, -232), (-1700, -214), (-1600, -214), (-1537, -207), (-1483, -191), (-1407, -205),
      (-1390, -219), (-1346, -223)]),
    ('Hansbekestraat', 8.0,
     [(-1335, -223), (-1307, -171), (-1290, -150), (-1267, -124), (-1220, -84), (-1194, -67), (-1112, -21),
      (-1033, 18), (-1000, 36), (-973, 45), (-954, 49), (-924, 55), (-897, 54)]),
    ('Barrierestraat', 7.0, [(-897, 54), (-893, 83), (-892, 108), (-892, 127), (-893, 143), (-900, 162)]),
    ('Komenstraat', 9.0,
     [(-900, 162), (-856, 178), (-839, 185), (-751, 217), (-655, 253), (-636, 260), (-627, 263), (-550, 292),
      (-515, 305), (-505, 308), (-412, 340), (-398, 343), (-370, 348)]),
    ('Duivenstraat', 5.0,
     [(-370, 348), (-308, 352), (-299, 345), (-288, 337), (-280, 333), (-252, 318), (-237, 313), (-207, 304),
      (-183, 297), (-145, 285), (-60, 258)]),
    ('Steenakker, behind the chapel block', 0.0, [(-60, 258), (-40, 298), (40, 300), (118, 300)]),
    ('Molenstraat', 7.0,
     [(125, 301), (124, 329), (124, 351), (125, 388), (130, 408), (132, 415), (133, 421), (135, 425), (136, 430),
      (138, 436), (147, 468)]),
]


def _offset_chain(pts, d):
    """Offset a polyline by d to its left (outward, north-west of the play area for a west->east chain)."""
    p = np.asarray(pts, float)
    if d == 0:
        return p
    out = []
    for i in range(len(p)):
        a = p[max(i - 1, 0)]
        b = p[min(i + 1, len(p) - 1)]
        t = b - a
        t /= max(np.hypot(*t), 1e-9)
        out.append(p[i] + np.array([-t[1], t[0]]) * d)
    return np.array(out)


def _build_play():
    north = np.vstack([_offset_chain(pts, d) for _, d, pts in EDGE])
    rest = [(360, 468), (450, 490),                                  # the railway east of the station
            (470, 300), (455, 120), (445, 20),                       # east: Speiestraat / Leiekaai end
            (283, -70), (148, -125), (25, -178),
            (25, -228), (-62, -244), (-78, -222),                    # the Border Post pocket at the bridge's south end
            (-170, -255), (-276, -305),
            (-385, -503), (-413, -634), (-459, -745), (-559, -854), (-701, -910), (-793, -907), (-1024, -812),
            (-1136, -743), (-1218, -698), (-1234, -723), (-1222, -791), (-1254, -811), (-1330, -807),
            (-1401, -766), (-1502, -666), (-1610, -582), (-1665, -535), (-1738, -478)]
    return np.vstack([north, np.array(rest, float)])


PLAY = _build_play()

LANDMARKS = {
    'town_hall': (5, 4), 'town_hall_facade_mid': (21, 8), 'sint_maartensplein': (35, 42),
    'church': (-141, -89), 'church_tower': (-176, -98),
    'bridge_north': (-5, -132), 'bridge_south': (-30, -178), 'bridge_mid': (-17, -154),
    'station': (207, 415), 'platforms': (247, 437), 'steenakker': (26, 224),
    'tobacco_museum': (-669, -273), 'windmill': (-690, -289),
    'museum_footbridge': (-656, -409), 'balokkenbrug': (-1364, -468),
    'old_arm_footbridge': (-400, -563), 'marina': (-370, -420), 'bird_hide': (-1239, -668),
    'park_cemetery': (-1479, -279), 'old_cemetery': (-875, 211), 'lege_kruise': (-370, 340),
    'building_site_field': (-1080, -320), 'vrijdagmarkt': (-95, -95),
    'wervicq_sud_church': (-6, -582), 'wervicq_chimney': (-718, -986),
}


def axis_of(poly):
    c = poly.mean(0)
    u, s, vt = np.linalg.svd(poly - c)
    a = vt[0]
    if a[0] < 0:
        a = -a
    return c, a, np.array([-a[1], a[0]])


def uv(p, c, a, n):
    p = np.asarray(p, float) - c
    return np.stack([p @ a, p @ n], -1)
