"""Landfall Valley's finish (DIRECTION_LOG 40): its kit materials and alpha flags (pure data: build_map_data.py and
blender_build.py both merge these, as they do fill_mats.py).

Materials: name -> (linear base colour factor, texture or None, texture repeat (m), roughness, metallic, phys), the
same tuple as build_map_data.MATERIALS. The strips' repeat is along the path only (their U runs 0..1 across it:
build_map_data.ribbon(across=True)); STRIP_FRINGE is the share of the strip's width each ragged edge may eat, so a
path's strip is drawn wider than the path by STRIP_WIDEN to keep its mean width.
"""

MATS = {
    # path strips (landfall_textures.py): a trodden earth footpath, a farm track's two ruts, a crushed gravel lane
    "LfPath": ((1.0, 1.0, 1.0), "lf_path_strip", 4.0, 0.95, 0.0, "soil"),
    "LfLane": ((1.0, 1.0, 1.0), "lf_lane_strip", 4.7, 0.95, 0.0, "soil"),
    "LfGravel": ((1.0, 1.0, 1.0), "lf_gravel_strip", 9.0, 0.9, 0.0, "gravel"),
    # the river's wet margin at the water (dress.shore()), a strip along each natural bank
    "LfMud": ((1.0, 1.0, 1.0), "lf_mud_strip", 5.2, 0.55, 0.0, "soil"),
    # crop and reed cards: a row of maize (4.4 m of row a repeat, 2.2 m tall), a reed belt (3 m, 1.5 m)
    "LfMaize": ((1.0, 1.0, 1.0), "lf_maize_card", 4.4, 0.8, 0.0, "foliage_thin"),
    "LfReeds": ((1.0, 1.0, 1.0), "lf_reeds_card", 3.0, 0.8, 0.0, "foliage_thin"),
    # the Dirt Bridge's (C1) old stone piers and abutments
    "LfStone": ((0.86, 0.84, 0.8), "riprap", 2.5, 0.85, 0.0, "concrete"),
}

# strips and cards cut their alpha (MASK); cards are emitted in both windings with their own normals
FLAGS = dict(LfPath=dict(alpha="mask", cull=True), LfLane=dict(alpha="mask", cull=True),
             LfGravel=dict(alpha="mask", cull=True), LfMud=dict(alpha="mask", cull=True),
             LfMaize=dict(alpha="mask", cull=True), LfReeds=dict(alpha="mask", cull=True))

# a strip's ragged edge eats up to this share of its width per side (landfall_textures.strips' fringe; the mean
# edge sits at 0.575 of it), so the strip is drawn wider than its path by this factor
STRIP_FRINGE = dict(LfPath=0.18, LfLane=0.06, LfGravel=0.1)
STRIP_WIDEN = {k: 1.0 / (1.0 - 2 * 0.575 * f) for k, f in STRIP_FRINGE.items()}
