"""The item palette (DIRECTION_LOG 41): every hard-surface item model paints its faces from one shared atlas.

Pure Python (no bpy), so both the Blender build scripts and `make_atlas.py` import it.

The atlas is 256 x 256: an 8 x 8 grid of 32 px swatches. A face is painted by pointing its UVs into a swatch
(`items_lib.paint`): U at the swatch's centre column, V along the swatch's soft vertical gradient by the face's
height in the item, so every item gets a gentle top light (the painted look of the style guide) from flat colour.
Colours are LINEAR RGB (Blender's Base Color), on the vibrant side of the style guide (DIRECTION_LOG 31 and 33:
saturated, lighter paint, metal capped at 0.45).

Swatch fields: (base linear rgb, roughness, metallic, emissive linear rgb or None).
Glowing swatches emit `emissive x EMIT_STRENGTH` (KHR_materials_emissive_strength in the GLB).
"""

GRID = 8
SWATCH = 32
SIZE = GRID * SWATCH
EMIT_STRENGTH = 3.0

# Tier colours from art/HALO_SHIELD_SPEC.md (T1 white, T2 blue, T3 violet, T4 gold).
TIER = {
    1: (0.85, 0.88, 0.92),
    2: (0.10, 0.45, 1.0),
    3: (0.55, 0.15, 1.0),
    4: (1.0, 0.62, 0.08),
}

SWATCHES = [
    # row 0: neutrals
    ("graphite", (0.045, 0.049, 0.058), 0.55, 0.0, None),
    ("slate", (0.10, 0.11, 0.125), 0.5, 0.0, None),
    ("gunmetal", (0.17, 0.175, 0.185), 0.38, 0.45, None),
    ("steel", (0.45, 0.46, 0.48), 0.32, 0.45, None),
    ("bone", (0.62, 0.585, 0.52), 0.55, 0.0, None),
    ("ivory", (0.80, 0.78, 0.74), 0.5, 0.0, None),
    ("rubber", (0.02, 0.02, 0.022), 0.85, 0.0, None),
    ("sand", (0.42, 0.32, 0.20), 0.7, 0.0, None),
    # row 1: materials
    ("olive", (0.16, 0.18, 0.10), 0.65, 0.0, None),
    ("olive_light", (0.30, 0.33, 0.18), 0.65, 0.0, None),
    ("brass", (0.72, 0.48, 0.16), 0.32, 0.45, None),
    ("copper", (0.64, 0.27, 0.10), 0.35, 0.45, None),
    ("cloth", (0.045, 0.047, 0.055), 0.85, 0.0, None),
    ("glass_amber", (0.26, 0.10, 0.012), 0.10, 0.0, None),  # brown fuel glass
    ("glass_green", (0.12, 0.32, 0.10), 0.12, 0.0, None),
    ("tan_cloth", (0.50, 0.40, 0.25), 0.8, 0.0, None),
    # row 2: accent paints (no glow)
    ("teal", (0.0, 0.60, 0.44), 0.45, 0.0, None),  # repair: green-teal
    ("amber", (1.0, 0.50, 0.06), 0.45, 0.0, None),
    ("ice", (0.20, 0.55, 1.0), 0.4, 0.0, None),
    ("red", (0.90, 0.14, 0.09), 0.45, 0.0, None),
    ("yellow", (1.0, 0.75, 0.05), 0.45, 0.0, None),
    ("smoke", (0.34, 0.38, 0.31), 0.6, 0.0, None),  # throwable_fx.ron grenade.smoke_color
    ("gas", (0.45, 0.62, 0.06), 0.5, 0.0, None),  # near throwable_fx.ron grenade.gas_color
    ("emp_body", (0.16, 0.18, 0.22), 0.35, 0.45, None),  # throwable_fx.ron grenade.emp_color
    # row 3: glows
    ("teal_glow", (0.0, 0.80, 0.55), 0.3, 0.0, (0.05, 1.0, 0.62)),
    ("amber_glow", (1.0, 0.55, 0.12), 0.3, 0.0, (1.0, 0.55, 0.12)),
    ("ice_glow", (0.05, 0.30, 1.0), 0.3, 0.0, (0.15, 0.50, 1.0)),  # shield: electric blue, never white
    ("white_glow", (0.90, 0.95, 1.0), 0.3, 0.0, (0.85, 0.92, 1.0)),
    ("gas_glow", (0.35, 1.0, 0.15), 0.3, 0.0, (0.35, 1.0, 0.15)),
    ("emp_glow", (0.25, 0.60, 1.0), 0.3, 0.0, (0.25, 0.60, 1.0)),
    ("fire_glow", (1.0, 0.50, 0.15), 0.3, 0.0, (1.0, 0.45, 0.10)),
    ("red_glow", (1.0, 0.15, 0.10), 0.3, 0.0, (1.0, 0.12, 0.08)),
    # row 4: tier glows (T1-T4) and deep accents
    ("t1_glow", TIER[1], 0.3, 0.0, TIER[1]),
    ("t2_glow", TIER[2], 0.3, 0.0, TIER[2]),
    ("t3_glow", TIER[3], 0.3, 0.0, TIER[3]),
    ("t4_glow", TIER[4], 0.3, 0.0, TIER[4]),
    ("teal_deep", (0.0, 0.30, 0.27), 0.5, 0.0, None),
    ("navy", (0.03, 0.06, 0.14), 0.55, 0.0, None),
    ("coral", (1.0, 0.36, 0.30), 0.45, 0.0, None),
    ("white_paint", (0.86, 0.86, 0.84), 0.45, 0.0, None),
    # row 5: more paints
    ("orange", (1.0, 0.30, 0.02), 0.45, 0.0, None),
    ("magenta", (0.85, 0.08, 0.55), 0.45, 0.0, None),
    ("green", (0.20, 0.75, 0.10), 0.45, 0.0, None),
    ("blue", (0.08, 0.30, 0.85), 0.45, 0.0, None),
    ("shell_red", (0.62, 0.06, 0.05), 0.4, 0.0, None),  # shotgun hulls
    ("foam", (0.07, 0.075, 0.08), 0.9, 0.0, None),  # case foam
    ("chrome", (0.70, 0.72, 0.75), 0.2, 0.45, None),
    ("dark_glass", (0.02, 0.025, 0.03), 0.08, 0.0, None),
    # row 6
    ("core_glow", (0.10, 0.62, 0.85), 0.2, 0.0, (0.30, 0.85, 1.0)),  # the halo core: pale energy cyan, no tier colour
]

assert len(SWATCHES) <= GRID * GRID, "the atlas holds 64 swatches"
INDEX = {name: i for i, (name, *_rest) in enumerate(SWATCHES)}
assert len(INDEX) == len(SWATCHES), "swatch names are unique"

# The gradient inside a swatch: V runs bottom (dark) to top (light) over the inner rows, margin px kept flat at both
# ends so mipmaps never bleed into the next row.
GRAD_MARGIN = 4
GRAD_LOW = 0.78
GRAD_HIGH = 1.10


def swatch_rect(name):
    """(u0, v0, u1, v1) of a swatch's paintable inner area in UV space (V up, Blender convention)."""
    i = INDEX[name]
    col, row = i % GRID, i // GRID
    # row 0 at the TOP of the image; UV v=1 is the top.
    x0 = col * SWATCH + SWATCH / 2
    top_px = row * SWATCH + GRAD_MARGIN
    bot_px = (row + 1) * SWATCH - GRAD_MARGIN
    u = x0 / SIZE
    v_top = 1.0 - top_px / SIZE
    v_bot = 1.0 - bot_px / SIZE
    return u, v_bot, u, v_top


def swatch_uv(name, t):
    """UV for a point in swatch `name` at gradient height t (0 bottom, 1 top)."""
    u, v0, _, v1 = swatch_rect(name)
    t = min(max(t, 0.0), 1.0)
    return u, v0 + (v1 - v0) * t
