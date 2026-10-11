"""The plan after the user's answers (DIRECTION_LOG 26): the real layout at 1:1 inside layout_real.PLAY (the top
cropped, no cut bands). Coordinates are the local frame (metres, x east, y north, origin the town hall), which is
also the game frame. Callouts are English only.
"""
# heat: hot / warm / quiet
ZONES = [
    # id, callout, loot, heat, polygon
    (1, 'Town Hall Square', 'L4', 'hot', [(-30, -45), (95, -45), (110, 85), (-20, 95)]),
    (2, 'Church Square', 'L3', 'hot', [(-260, -160), (-55, -145), (-45, -45), (-260, -40)]),
    (3, 'Market Square', 'L3 (police L4)', 'hot', [(-60, 150), (135, 150), (125, 298), (-40, 296), (-60, 258)]),
    (4, 'Old Town', 'L2', 'warm', [(-300, -40), (-30, -40), (-20, 95), (-60, 150), (-300, 150)]),
    (5, 'Border Bridge', 'L2', 'hot', [(-75, -150), (35, -110), (20, -235), (-90, -235)]),
    (6, 'Station', 'L3', 'warm', [(122, 330), (465, 330), (452, 488), (140, 470)]),
    (7, 'East Quay', 'L2', 'warm', [(95, -60), (445, 15), (465, 330), (135, 330), (110, 85)]),
    (8, 'North Roads', 'L2', 'warm', [(-650, 150), (-60, 150), (-60, 258), (-183, 297), (-299, 345), (-412, 340),
                                      (-627, 263), (-650, 255)]),
    (9, 'Long Terraces', 'L1-L2', 'warm', [(-900, 54), (-900, 162), (-650, 255), (-650, 150), (-300, 150),
                                           (-300, -175), (-600, -230), (-760, -230), (-920, -250)]),
    (10, 'Tobacco Museum & Windmill', 'L3', 'warm', [(-760, -335), (-590, -335), (-590, -230), (-760, -230)]),
    (11, 'Marina', 'L2', 'warm', [(-560, -400), (-290, -312), (-385, -503), (-405, -600), (-430, -640),
                                  (-560, -560)]),
    (12, 'Nature Park', 'L1 stashes', 'quiet', [(-1700, -545), (-1364, -515), (-1000, -505), (-700, -455),
                                                (-560, -400), (-560, -560), (-420, -640), (-560, -850), (-800, -905),
                                                (-1230, -705), (-1400, -766), (-1600, -590)]),
    (13, 'West Cemetery', 'L2', 'quiet', [(-1745, -470), (-1745, -232), (-1537, -207), (-1346, -223),
                                          (-1340, -425), (-1600, -470)]),
    (14, 'West Estate', 'L1-L2', 'quiet', [(-1346, -223), (-1290, -150), (-1112, -21), (-1000, 36), (-900, 54),
                                           (-920, -250), (-1000, -420), (-1340, -425)]),
]
SPAWNS = [
    ('S1', 'Cemetery Gate', 'W', (-1738, -310)),
    ('S2', 'West Estate', 'W', (-1180, -58)),
    ('S3', 'Main Road West', 'W', (-880, 178)),
    ('S4', 'Roundabout', 'E', (-370, 352)),
    ('S5', 'Rail Yard', 'E', (430, 478)),
    ('S6', 'East Quay', 'E', (452, 120)),
    ('S7', 'Bird Hide (16 players)', 'W', (-1240, -700)),
    ('S8', 'Old River Bend (16 players)', 'E', (-720, -900)),
]
EXTRACTS = [
    ('X1', 'West Road', 'always', 'east spawns', (-1742, -232),
     'the road west out of town at the cemetery corner'),
    ('X2', 'Rail Yard', 'always', 'west spawns', (462, 486), 'along the tracks east of the platforms'),
    ('X3', 'Border Post', 'conditional', 'everyone', (-30, -222),
     'south end of the road bridge: raise the barrier from the booth on the north bridgehead; it opens 60 s later and '
     'a siren sounds'),
    ('X4', 'Marina Boat', 'paid', 'everyone', (-370, -425), 'pay at the harbour-master kiosk; a boat comes in 40 s'),
    ('X5', 'Last Train', 'timed', 'east spawns', (250, 437),
     'platform 1: opens at 20:00, one squad, leaves 60 s after the first squad boards'),
    ('X6', 'Old River Footbridge', 'conditional', 'west spawns', (-400, -563),
     'no backpack: the footbridge over the old river arm is fenced off; squeeze round the end of the railing'),
]
CROSSINGS = [
    ('C1', 'Museum Footbridge', (-656, -409), 'high steel footbridge, deck ~8 m over the water, 138 m with ramps'),
    ('C2', 'West Footbridge', (-1364, -468), 'high footbridge on earth ramps, deck ~10 m over the water, 131 m'),
    ('C3', 'Border Bridge', (-17, -154), 'the road bridge, 74 x 18 m: leads only to the Border Post (X3)'),
]
PERCHES = [
    ('T', 'Church belfry', (-176, -98), 30),
    ('W', 'Windmill ring', (-690, -289), 3),
    ('O', 'Nature-park lookout', (-1160, -650), 6),
]
SIGHTLINES = [
    ('L1', 'Belfry -> Town Hall Square', (-176, -98), (35, 42)),
    ('L2', 'Belfry -> Border Bridge', (-176, -98), (-17, -154)),
    ('L3', 'Belfry -> Market Square', (-176, -98), (26, 224)),
    ('L4', 'Border Bridge -> Museum Footbridge, along the water', (-17, -154), (-656, -409)),
    ('L5', 'Museum Footbridge -> West Footbridge, along the water', (-656, -409), (-1364, -468)),
    ('L6', 'Station platforms -> East Quay', (247, 437), (300, 60)),
]
# the canal centreline (OSM), west -> east, for the route model
CANAL = [(-1705, -516), (-1538, -470), (-1298, -456), (-1150, -472), (-1005, -467), (-870, -456), (-739, -428),
         (-255, -246), (-170, -214), (148, -82), (283, -29), (357, -9), (485, 46)]
