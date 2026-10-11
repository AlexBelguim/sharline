"""The self-storage site's kit materials, alpha/emission flags and review views (pure data: build_map_data.py and
blender_build.py both merge these, so the two stay in step without importing each other).

Materials: name -> (linear base colour factor, texture or None, texture repeat (m), roughness, metallic, phys), the
same tuple as build_map_data.MATERIALS. Colour factors stay at or below 1 (glTF clamps them); brighter tints are baked
into the textures by paint_storage.py. The site also uses the plant's materials (PAsphalt, PYard, PRoofSheet, PGalv,
PSteel, PSheet, PDecal, PWeeds, PPalette, PFence, PWinFrame, PSign, PCeiling, PTile, PPlaster, PGrating, Glass).
"""

MATS = {
    # beige painted blockwork and render (rows' piers and walls, the block, the office), 2 m a repeat
    "SRender": ((1.0, 1.0, 1.0), "storage_render", 2.0, 0.85, 0.0, "concrete"),
    # the block's teal-green lower band
    "SRenderTeal": ((1.0, 1.0, 1.0), "storage_render_teal", 2.0, 0.8, 0.0, "concrete"),
    # roll-up door curtains: a 2 x 2 atlas of worn teal curtains, each cell mapped once over a door
    "SCurtain": ((1.0, 1.0, 1.0), "storage_curtain", 1.0, 0.5, 0.25, "sheet_metal"),
    # teal painted sheet metal (fascias, door hoods, the lift doors), chipped, 1 m a repeat
    "STeal": ((1.0, 1.0, 1.0), "storage_teal_metal", 1.0, 0.55, 0.25, "sheet_metal"),
    # weld mesh above the indoor partitions (alpha mask: bullets and sight pass, a player clip stops players)
    "SMesh": ((1.0, 1.0, 1.0), "storage_mesh", 0.5, 0.5, 0.6, "metal_heavy"),
    # pale corrugated partitions and unit linings (the site texture, lighter)
    "SSheet": ((0.92, 0.93, 0.92), "metal_corrugated_site", 2.0, 0.6, 0.25, "sheet_metal"),
    # dark interior of closed units seen through a gap, and the lift shaft
    "SVoid": ((0.035, 0.035, 0.04), None, 1.0, 0.95, 0.0, "concrete"),
    # fluorescent tubes and lamp lenses (emissive)
    "SLamp": ((0.95, 0.95, 0.9), None, 1.0, 0.3, 0.0, "glass"),
}

FLAGS = dict(SMesh=dict(alpha="mask"), SLamp=dict(emit=((1.0, 0.95, 0.85), 2.2)))

# Review views (blender_build.py): name -> (eye (x, y, z above ground or absolute 'abs'), target, lens mm[, opts]).
# The storage yard is at z 3.5.
VIEWS = {
    "storage_air": ((1046.0, 708.0, 82.0, "abs"), (1150.0, 832.0, 3.5, "abs"), 28),
    "storage_gate": ((1146.0, 738.0, 1.7), (1146.0, 800.0, 3.5), 26),
    "storage_aisle": ((1103.0, 785.0, 5.2, "abs"), (1103.0, 880.0, 5.0, "abs"), 24),
    "storage_aisle_mid": ((1123.0, 830.0, 5.2, "abs"), (1123.0, 880.0, 5.0, "abs"), 24),
    "storage_block": ((1168.0, 784.0, 5.2, "abs"), (1197.0, 822.0, 7.0, "abs"), 22),
    "storage_roofs": ((1133.5, 799.0, 8.2, "abs"), (1185.0, 868.0, 6.0, "abs"), 24),
    "storage_unit": ((1127.4, 856.6, 4.65, "abs"), (1133.0, 855.4, 4.3, "abs"), 20, dict(exposure=0.6)),
    "storage_office": ((1135.6, 772.6, 5.1, "abs"), (1121.5, 767.0, 4.4, "abs"), 18, dict(exposure=0.8)),
    "storage_corridor": ((1198.0, 818.5, 5.1, "abs"), (1198.0, 860.0, 4.8, "abs"), 22, dict(exposure=0.9)),
    "storage_walkway": ((1188.1, 859.0, 8.7, "abs"), (1188.1, 808.0, 8.0, "abs"), 22),
    "storage_garage": ((1171.0, 885.5, 5.1, "abs"), (1173.0, 875.0, 4.3, "abs"), 22),
    "storage_hall": ((1201.5, 807.2, 6.3, "abs"), (1191.0, 814.5, 6.2, "abs"), 18, dict(exposure=0.8)),
    "storage_moveout": ((1124.5, 813.0, 5.1, "abs"), (1114.0, 816.4, 4.2, "abs"), 22),
}
