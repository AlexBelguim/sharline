"""Phase-A plan in the game frame (= the local frame with the three cut bands closed; the town hall stays at 0,0).

Zones, spawns, extracts, crossings, perches and sightlines for zone_plan.png and PLAN.md.
"""
# heat: hot / warm / quiet
ZONES = [
    # id, name, loot, heat, polygon (game metres)
    (1, 'Town Hall & Sint-Maartensplein', 'L4', 'hot', [(-30, -45), (95, -45), (110, 85), (-20, 95)]),
    (2, 'Church & Vrijdagmarkt', 'L3', 'hot', [(-260, -160), (-55, -145), (-45, -45), (-260, -40)]),
    (3, 'Steenakker', 'L3 (police L4)', 'hot', [(-70, 150), (135, 150), (135, 310), (-70, 310)]),
    (4, 'Old-centre streets', 'L2', 'warm', [(-300, -40), (-30, -40), (-20, 95), (-70, 150), (-300, 150)]),
    (5, 'Road bridge & Border Post', 'L2', 'hot', [(-75, -150), (35, -110), (20, -235), (-90, -235)]),
    (6, 'Station & rail yard', 'L3', 'warm', [(100, 330), (465, 330), (465, 490), (100, 450)]),
    (7, 'Leiekaai & Speiestraat', 'L2', 'warm', [(95, -60), (445, 15), (465, 330), (135, 330), (110, 85)]),
    (8, 'Lege Kruise & north centre', 'L2', 'warm', [(-490, 150), (-70, 150), (-70, 310), (100, 330), (100, 450),
                                                      (-490, 445)]),
    (9, 'Kasteelstraat & Koestraat', 'L1-L2', 'warm', [(-650, -175), (-300, -175), (-300, 150), (-650, 150)]),
    (10, 'Tobacco Museum & windmill', 'L3', 'warm', [(-665, -305), (-480, -305), (-480, -175), (-665, -175)]),
    (11, 'Balokken East: marina, campers, cafe', 'L2', 'warm', [(-480, -340), (-275, -300), (-262, -565),
                                                                 (-480, -565)]),
    (12, 'Balokken nature park', 'L1 stashes', 'quiet', [(-1020, -335), (-480, -340), (-480, -565), (-570, -795),
                                                         (-1020, -645)]),
    (13, 'Parkbegraafplaats (west cemetery)', 'L2', 'quiet', [(-1345, -275), (-1020, -275), (-1020, 40),
                                                               (-1345, 85)]),
    (14, 'West residential & Komenstraat', 'L1-L2', 'quiet', [(-1020, -275), (-665, -305), (-650, 150), (-490, 150),
                                                               (-490, 380), (-860, 330), (-1260, 170), (-1345, 85),
                                                               (-1020, 40)]),
    (15, 'Old cemetery', 'L1', 'quiet', [(-860, 200), (-670, 200), (-670, 360), (-860, 330)]),
]
SPAWNS = [
    ('S1', 'West Gate', 'W', (-1335, -60)),
    ('S2', 'Komen Road', 'W', (-1190, 175)),
    ('S3', 'Old Cemetery', 'W', (-730, 372)),
    ('S4', 'Speldenstraat', 'E', (-290, 440)),
    ('S5', 'Rail Yard', 'E', (430, 478)),
    ('S6', 'Leiekaai', 'E', (452, 120)),
    ('S7', 'Bird Hide (16 players)', 'W', (-1000, -635)),
    ('S8', 'Old Arm South (16 players)', 'E', (-550, -775)),
]
EXTRACTS = [
    ('X1', 'Komen Road', 'always', 'east spawns', (-1330, 90), 'the road west into Comines-Warneton, past the cemetery'),
    ('X2', 'Rail Yard', 'always', 'west spawns', (462, 486), 'along the tracks east of the platforms'),
    ('X3', 'Border Post', 'conditional', 'everyone', (-38, -205),
     'south end of the road bridge: raise the barrier from the booth on the north bridgehead; it opens 60 s later and a '
     'siren sounds'),
    ('X4', 'Marina Boat', 'paid', 'everyone', (-370, -425), 'pay at the harbour-master kiosk; a boat comes in 40 s'),
    ('X5', 'Last Train', 'timed', 'east spawns', (250, 437),
     'platform 1: opens at 20:00, one squad, leaves 60 s after the first squad boards'),
    ('X6', 'Old-Arm Footbridge', 'conditional', 'west spawns', (-350, -538),
     'no backpack: the footbridge is fenced off, squeeze round the end of the railing over the water'),
]
CROSSINGS = [
    ('C1', 'Museum Footbridge', (-549, -355), 'high steel footbridge on ramps, deck ~8 m over the water, 138 m'),
    ('C2', 'Balokkenbrug', (-971, -271), 'high footbridge on earth ramps, deck ~10 m over the water, 131 m'),
    ('C3', 'Road Bridge', (-17, -154), 'the road bridge, 74 m x 18 m, white girders and two leaning masts'),
    ('C4', 'Lock Walkway (proposed)', (-262, -262), 'gate walkway over the old-arm mouth: makes C3 a real crossing'),
]
PERCHES = [
    ('T', 'Church belfry', (-176, -98), 30),
    ('W', 'Windmill stage', (-583, -235), 3),
    ('O', 'Balokken lookout', (-770, -475), 6),
]
SIGHTLINES = [
    ('L1', 'Belfry -> Sint-Maartensplein', (-176, -98), (35, 42)),
    ('L2', 'Belfry -> road bridge', (-176, -98), (-17, -154)),
    ('L3', 'Belfry -> Steenakker', (-176, -98), (26, 224)),
    ('L4', 'Road bridge -> museum footbridge, along the water', (-17, -154), (-549, -355)),
    ('L5', 'C1 deck -> C2 deck, along the water', (-549, -355), (-971, -271)),
    ('L6', 'Station platforms -> Leiekaai', (247, 437), (300, 60)),
]
