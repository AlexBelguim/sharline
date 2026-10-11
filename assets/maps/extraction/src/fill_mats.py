"""The extraction fill's kit materials, alpha/emission flags and review views (pure data: build_map_data.py and
blender_build.py both merge these, as they do storage_mats.py).

Materials: name -> (linear base colour factor, texture or None, texture repeat (m), roughness, metallic, phys), the
same tuple as build_map_data.MATERIALS. The fill builds mostly from the plant's materials (PConcrete, PBrick,
PBoard, PRoofSheet, PSteel, PYard, PGravel, PMud, PSandbag, PDecal, PWeeds, PWinFrame, Glass, PPlaster, PTile).
"""

MATS = {
    # silage under black sheeting, and the clamp's packed face (fermented grass)
    "FSilageSheet": ((0.05, 0.055, 0.06), None, 1.0, 0.35, 0.0, "fabric"),
    "FSilage": ((0.30, 0.27, 0.12), None, 1.0, 0.95, 0.0, "foliage_dense"),
    # soot-blackened steel of the burnt barn
    "FBurnt": ((0.10, 0.09, 0.085), None, 1.0, 0.8, 0.2, "metal_heavy"),
    # a pond's still water
    "FPond": ((0.06, 0.09, 0.07), None, 1.0, 0.05, 0.0, "water"),
    # the market garden's torn polytunnel film (paint_fill.py: straight alpha about 0.5, holes 0), 4 m a repeat
    "FFilm": ((1.0, 1.0, 1.0), "polytunnel_film", 4.0, 0.35, 0.0, "plastic"),
    # the embankment camp's tarps
    "FTarpBlue": ((0.10, 0.22, 0.48), None, 1.0, 0.75, 0.0, "fabric"),
    "FTarpGreen": ((0.17, 0.30, 0.17), None, 1.0, 0.8, 0.0, "fabric"),
}

FLAGS = dict(FFilm=dict(alpha="blend"))

# Review views (blender_build.py): name -> (eye (x, y, z above ground or absolute 'abs'), target, lens mm[, opts]).
VIEWS = {
    # zone 1: the bridge checkpoint and the apiary orchard, from the bridge's east end and from above
    "fill_bridgehead": ((692.0, 567.0, 1.7), (760.0, 588.0, 1.2), 24),
    "fill_bridgehead_air": ((690.0, 490.0, 62.0, "abs"), (745.0, 615.0, 0.0), 26),
    # zone 2: Line Farm under the power line, from the pylon lane and from above
    "fill_linefarm": ((986.0, 478.0, 1.7), (1030.0, 420.0, 3.5), 24),
    "fill_linefarm_air": ((955.0, 345.0, 62.0, "abs"), (1030.0, 445.0, 2.0, "abs"), 26),
    # zone 3: Dike Farm, from the field west of it and from above
    "fill_dikefarm": ((322.0, 57.0, 1.7), (385.0, 92.0, 2.5), 24),
    "fill_dikefarm_air": ((300.0, -40.0, 70.0, "abs"), (395.0, 95.0, -1.0, "abs"), 26),
    # round 2. Zone 4: the embankment camp under the highway embankment, from the field path and from above
    "fill_camp": ((946.0, 642.0, 1.7), (990.0, 650.0, 3.0), 24),
    "fill_camp_air": ((915.0, 575.0, 62.0, "abs"), (985.0, 645.0, 5.0, "abs"), 26),
    # zone 5: the market garden on the West Fields lane
    "fill_market": ((150.0, 620.0, 1.7), (185.0, 650.0, 2.0), 24),
    "fill_market_air": ((110.0, 590.0, 60.0, "abs"), (178.0, 664.0, 2.0, "abs"), 26),
    # zone 6: Line Junction and the dike sandbags
    "fill_junction": ((880.0, 80.0, 1.7), (910.0, 110.0, 2.5), 24),
    "fill_junction_air": ((860.0, -20.0, 60.0, "abs"), (920.0, 70.0, -1.0, "abs"), 26),
    # zone 7: the logging camp on the Forest Track
    "fill_logging": ((708.0, 922.0, 1.7), (748.0, 948.0, 3.0), 24),
    "fill_logging_air": ((690.0, 880.0, 55.0, "abs"), (742.0, 942.0, 2.0, "abs"), 26),
    # zone 8: the chapel crossroads (the bus stop lay-by, the stall, the stalled cars) and the bus stop by the link
    "fill_chapel": ((215.0, 488.0, 1.7), (275.0, 515.0, 1.5), 24),
    "fill_chapel_air": ((220.0, 440.0, 55.0, "abs"), (270.0, 510.0, 1.0, "abs"), 26),
    "fill_busstop": ((455.0, 540.0, 1.7), (500.0, 565.0, 1.5), 24),
}
