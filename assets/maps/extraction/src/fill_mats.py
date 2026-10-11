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
}

FLAGS = {}

# Review views (blender_build.py): name -> (eye (x, y, z above ground or absolute 'abs'), target, lens mm[, opts]).
VIEWS = {
    # zone 1: the bridge checkpoint and the apiary orchard, from the bridge's east end and from above
    "fill_bridgehead": ((692.0, 567.0, 1.7), (760.0, 588.0, 1.2), 24),
    "fill_bridgehead_air": ((690.0, 490.0, 62.0, "abs"), (745.0, 615.0, 0.0), 26),
    # zone 2: Line Farm under the power line, from the pylon lane and from above
    "fill_linefarm": ((986.0, 468.0, 1.7), (1030.0, 420.0, 3.5), 24),
    "fill_linefarm_air": ((955.0, 345.0, 62.0, "abs"), (1030.0, 445.0, 2.0, "abs"), 26),
    # zone 3: Dike Farm, from the field west of it and from above
    "fill_dikefarm": ((322.0, 57.0, 1.7), (385.0, 92.0, 2.5), 24),
    "fill_dikefarm_air": ((300.0, -40.0, 70.0, "abs"), (395.0, 95.0, -1.0, "abs"), 26),
}
