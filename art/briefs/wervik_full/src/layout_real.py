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
