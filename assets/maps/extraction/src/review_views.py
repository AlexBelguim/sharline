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
    "lf_edge_east": ((1262.0, 577.0, 1.7), (1340.0, 576.0, 3.0), 26),
    "lf_edge_north": ((400.0, 1094.0, 1.7), (400.0, 1160.0, 3.0), 26),
    "lf_edge_west": ((6.0, 300.0, 1.7), (-60.0, 300.0, 3.0), 26),
}

# Landfall Valley's finish (DIRECTION_LOG 40): `--render finish` renders these, and the crossings named below, into
# ../renders/landfall/finish/<view>_<tag>.jpg, per area.
FINISH = {
    # the highway: the stalled queue behind the incident, the incident from above, a gantry, the cutting, the tail
    "fin_hw_queue": ((1108.0, 597.0, 12.5, "abs"), (1062.0, 655.0, 11.4, "abs"), 26),
    "fin_hw_incident_air": ((1010.0, 575.0, 38.0), (1068.0, 636.0, 0.0), 28),
    "fin_hw_gantry": ((932.0, 845.0, 1.8), (1005.7, 729.6, 4.0), 28),
    "fin_hw_cutting": ((864.0, 1004.0, 1.8), (898.0, 930.0, 2.5), 26),
    "fin_hw_tail": ((1196.0, 450.0, 1.8), (1117.0, 559.0, 1.5), 28),
    # fields: the stubble field, the south-east harvest, the maize, the pasture, the ploughing, from above
    "fin_fld_stubble": ((205.0, 535.0, 1.7), (120.0, 565.0, 0.4), 24),
    "fin_fld_harvest": ((800.0, 125.0, 1.7), (900.0, 85.0, 0.5), 24),
    "fin_fld_maize": ((304.0, 468.0, 1.7), (420.0, 470.0, 1.2), 24),
    "fin_fld_maize_e": ((912.0, 428.0, 1.7), (1000.0, 375.0, 1.0), 24),
    "fin_fld_pasture": ((62.0, 282.0, 1.7), (180.0, 170.0, 0.5), 24),
    "fin_fld_tractor": ((420.0, 176.0, 1.7), (448.0, 142.0, 1.0), 26),
    "fin_fld_air": ((180.0, 330.0, 90.0), (300.0, 480.0, 0.0), 26),
    # paths: a field lane, a footpath, a gravel lane
    "fin_path_lane": ((505.0, 324.0, 1.7), (580.0, 316.0, 0.0), 24),
    "fin_path_foot": ((1068.5, 50.4, 1.7), (1047.0, 118.0, 0.0), 24),
    "fin_path_gravel": ((124.0, 560.0, 1.7), (133.0, 640.0, 0.0), 24),
    # the river's banks away from the crossings
    "fin_river_east": ((674.0, 455.0, 1.6), (652.0, 405.0, -1.5, "abs"), 24),
    "fin_river_west": ((600.0, 380.0, 1.6), (622.0, 430.0, -1.5, "abs"), 24),
    # woods: the South Woods' edge, the West Woods, the Riverside Woods
    "fin_woods_south": ((300.0, 160.0, 1.7), (220.0, 160.0, 4.0), 24),
    "fin_woods_west": ((120.0, 420.0, 1.7), (40.0, 420.0, 5.0), 24),
    "fin_woods_riverside": ((760.0, 700.0, 1.7), (760.0, 780.0, 4.0), 24),
    # roadside: the Old Road west of the estate
    "fin_road_old": ((300.0, 514.0, 1.7), (420.0, 532.0, 1.0), 24),
}
# the crossings' and the river's views from the ground review, rendered with the finish's
FINISH_CROSSINGS = ["lf_c1_west", "lf_c2_west", "lf_c2_east", "lf_c3_west", "lf_o1_west", "lf_river_bank"]
