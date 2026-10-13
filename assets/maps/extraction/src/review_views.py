"""Review views of Landfall Valley's ground fixes (DIRECTION_LOG 38): every crossing, the roads, the river edges,
the site edges and the map edge, at eye level and from above. Pure data for blender_build.py:

    blender -b --factory-startup -P blender_build.py -- --render landfall --tag before --terrain-step 1
    blender -b --factory-startup -P blender_build.py -- --render landfall --tag after --terrain-step 1

`landfall` renders every view below into ../renders/landfall/<view>_<tag>.jpg. Each view: (eye, target, lens[, opts]):
eye and target are (x, y, z above the ground) or (x, y, z, "abs") in design metres.
"""

VIEWS = {
    # C2 Road Bridge (the Old Road): the west approach, the west bank under the deck, from above
    "lf_c2_west": ((622.0, 563.6, 1.7), (663.0, 565.0, 0.6), 24),
    "lf_c2_east": ((704.0, 566.0, 1.7), (663.0, 564.8, 0.6), 24),
    "lf_c2_bank": ((628.0, 545.0, 1.6), (650.0, 563.5, -1.8, "abs"), 22),
    "lf_c2_air": ((640.0, 522.0, 30.0, "abs"), (663.0, 565.0, -1.0, "abs"), 28),
    # C1 Dirt Bridge (the Forest Track): both approaches and from above
    "lf_c1_west": ((522.0, 903.6, 1.7), (563.6, 911.9, 0.3), 24),
    "lf_c1_east": ((606.0, 920.0, 1.7), (563.6, 911.9, 0.3), 24),
    "lf_c1_air": ((546.0, 872.0, 28.0, "abs"), (563.6, 911.9, -1.0, "abs"), 28),
    # C3 the Weir: the west path's end, the plant's end, from above
    "lf_c3_west": ((572.0, 311.0, 1.7), (614.0, 316.5, 0.3), 24),
    "lf_c3_east": ((655.0, 318.5, 1.7), (614.0, 315.5, 0.3), 24),
    "lf_c3_air": ((598.0, 282.0, 30.0, "abs"), (614.0, 316.0, -1.0, "abs"), 28),
    # O1 the overpass (the Forest Track over the highway cutting): the west approach, from above, from the deck below
    "lf_o1_west": ((848.0, 929.5, 1.7), (899.0, 929.0, 2.4, "abs"), 24),
    "lf_o1_east": ((950.0, 928.5, 1.7), (899.0, 929.0, 2.4, "abs"), 24),
    "lf_o1_air": ((876.0, 884.0, 34.0, "abs"), (899.0, 929.0, 0.0, "abs"), 28),
    "lf_o1_under": ((912.9, 899.9, 1.7), (899.0, 929.0, 3.0, "abs"), 26),
    # U1 the underpass (the Old Road under the embankment): the west portal, from above
    "lf_u1_west": ((1052.0, 553.7, 1.7), (1116.0, 562.0, 1.5), 24),
    "lf_u1_air": ((1078.0, 512.0, 40.0, "abs"), (1116.0, 562.0, 5.0, "abs"), 28),
    # the highway deck on its embankment (its asphalt), at eye level
    "lf_highway_deck": ((1144.9, 520.2, 1.7), (1235.3, 399.9, 1.2), 26),
    # junctions: the Old Road with the plant road and the container park access; with the storage road
    "lf_junction_plant": ((838.0, 545.0, 7.0), (857.0, 559.0, 0.0), 26),
    "lf_junction_storage": ((1160.0, 552.0, 7.0), (1173.0, 568.0, 0.0), 26),
    # dirt paths over ditches and banks: the South Woods path, the east towpath by the outfall
    "lf_path_southwoods": ((168.0, 279.0, 1.7), (200.0, 292.0, 0.0), 24),
    "lf_towpath_e5": ((656.0, 290.0, 1.7), (648.0, 262.0, 0.0), 24),
    # the river: the west bank looking downstream; the hedgerow that ran into the water
    "lf_river_bank": ((622.0, 662.0, 1.7), (655.0, 600.0, -2.9, "abs"), 26),
    "lf_hedge_river": ((540.0, 750.0, 16.0, "abs"), (575.0, 790.0, -2.0, "abs"), 26),
    # sites: the container park's south-east corner and its site office, the plant gate, the Showhome slot's edges
    "lf_cp_edge": ((932.0, 598.0, 1.7), (912.0, 626.0, 0.5), 24),
    "lf_plant_gate": ((862.0, 412.0, 1.7), (857.0, 394.0, 0.0), 24),
    "lf_showhome_east": ((562.0, 742.0, 1.7), (522.0, 762.0, 0.5), 24),
    "lf_showhome_south": ((400.0, 556.0, 1.7), (400.0, 600.0, 0.5), 24),
    # the map's edge: the south dike, the east palisade, the north and west woods
    "lf_edge_south": ((400.0, 6.0, 1.7), (400.0, -60.0, 0.0), 26),
    "lf_edge_east": ((1290.0, 450.0, 1.7), (1360.0, 450.0, 2.0), 26),
    "lf_edge_north": ((400.0, 1094.0, 1.7), (400.0, 1160.0, 3.0), 26),
    "lf_edge_west": ((6.0, 300.0, 1.7), (-60.0, 300.0, 3.0), 26),
}
