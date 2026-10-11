"""Two material storage yards laid out as fight spaces (user request 2026-10-11, refs worksite_yard_ref_1/2).

- LAYDOWN (west yard, x 311.5..334.5, y 749..799): brick and block pallets in groups (some double-stacked to full
  height), timber and plasterboard stacks, pipe stacks and concrete pipes, cable drums, tarped stacks, an IBC tank,
  two store containers (one with pallet steps up to its roof) and a parked van.
- REBAR (east yard, x 452.5..467.5, y 790..840): A-frame rebar racks, rebar cages on trestles, scaffold bundles,
  formwork stacks, a cement mixer with bag pallets, a store container (roof reachable), a pickup.

Each yard is a grid of staggered clusters with lanes about 3 m wide and cross-lanes: a mix of full-height cover
(>= 1.6 m: containers, double-stacked pallets, racks, vehicles, skips), crouch cover (0.6-1.3 m: single pallets,
drums, pipe stacks, cages) and open gaps; two or three entries; no lane runs straight through the whole yard.
Every piece is a catalog prop with its own collision, so bullets stop where the visuals are solid.
cover_rows() classifies the placements for the top-down cover diagram (review_yards.py).
"""
LAYDOWN = [311.5, 749.0, 334.5, 799.0]
REBAR = [452.5, 790.0, 467.5, 840.0]


def _stack(pid, x, y, yaw, h, n=2):
    """n of the same pallet prop stacked (z steps of its height)."""
    return [(pid, x, y, round(k * h, 3), yaw, False) for k in range(n)]


def laydown():
    r = []
    # Row 1 (y 750..758): bricks double-stacked by the south entry, timber, the first container with its steps.
    r += _stack('brick_pallet', 313.4, 751.4, 0, .88) + _stack('brick_pallet', 314.8, 751.4, 0, .88)
    r += [('brick_pallet_used', 313.8, 753.4, 8, 0, False), ('timber_stack', 321.0, 751.6, 90, 0, False),
          ('timber_stack', 321.0, 751.6, 92, .5, False), ('plasterboard_stack', 323.4, 752.0, 0, 0, False)]
    r += [('site_container', 330.9, 756.0, 0, 0, False)]
    r += [('block_pallet', 327.0, 755.6, 90, 0, False), ('block_pallet', 327.0, 755.6, 90, 1.23, False),
          ('pallet_empty', 327.1, 757.6, 10, 0, False)]
    # Row 2 (y 761..769): pipe stacks and concrete pipes (crouch / half cover), tarped stacks with an IBC and drums.
    r += [('pipe_stack', 315.0, 762.6, 0, 0, False), ('concrete_pipe', 314.4, 765.6, 90, 0, False),
          ('concrete_pipe', 316.6, 765.4, 92, 0, False)]
    r += [('tarped_stack', 322.6, 763.0, 0, 0, False), ('tarped_stack', 322.6, 763.0, 2, .93, False),
          ('ibc_tank', 324.9, 763.1, 0, 0, False), ('cable_drum', 323.4, 766.6, 90, 0, False),
          ('cable_drum', 325.6, 767.4, 70, 0, False)]
    r += _stack('block_pallet', 330.4, 763.2, 0, 1.23) + [('insulation_rolls', 332.6, 763.4, 0, 0, False),
                                                          ('cement_bag_pallet', 330.8, 766.4, 15, 0, False)]
    # Row 3 (y 772..782): the second container across the west half, bricks and rebar in the middle, the van.
    r += [('site_container_rust', 315.0, 775.2, 0, 0, False)]
    r += _stack('brick_pallet', 321.2, 774.4, 90, .88) + [('brick_pallet_used', 323.2, 774.8, 0, 0, False),
                                                         ('rebar_bundle_6m', 322.4, 778.6, 0, 0, False),
                                                         ('mortar_tub', 324.6, 777.0, 0, 0, False)]
    r += [('panel_van_sage', 330.6, 776.6, 0, 0, False), ('jerry_cans', 333.2, 780.4, 30, 0, False)]
    # Row 4 (y 785..797): timber and formwork, a skip, blocks double-stacked, a tarped stack by the north entry.
    r += [('timber_stack', 314.6, 786.4, 0, 0, False), ('timber_stack', 314.6, 787.6, 3, 0, False),
          ('formwork_stack', 314.2, 790.4, 10, 0, False), ('formwork_stack', 314.2, 790.4, 12, .25, False),
          ('loose_timber_boards', 315.2, 794.0, 80, 0, False)]
    r += [('rolloff_skip_rubble', 322.4, 790.8, 90, 0, False)]
    r += _stack('block_pallet', 329.6, 786.8, 90, 1.23) + [('block_pallet', 331.6, 787.0, 90, 0, False),
                                                          ('tarped_stack', 330.4, 791.6, 0, 0, False),
                                                          ('gas_bottle', 332.6, 793.6, 0, 0, False),
                                                          ('site_generator', 330.6, 795.6, 0, 0, False)]
    return r


def rebar_yard():
    r = []
    # South entry (y 790): scaffold bundles either side.
    r += [('scaffold_bundle', 455.0, 793.0, 0, 0, False), ('scaffold_bundle', 455.0, 793.0, 2, .62, False),
          ('scaffold_bundle', 464.4, 792.6, 0, 0, False)]
    # Racks and cages (the yard's spine, staggered).
    r += [('rebar_rack', 455.4, 799.0, 0, 0, False), ('rebar_cage', 463.8, 798.4, 0, 0, False),
          ('rebar_cage', 463.8, 799.8, 0, 0, False)]
    r += [('site_container', 460.2, 806.4, 90, 0, False), ('block_pallet', 457.6, 804.6, 0, 0, False),
          ('block_pallet', 457.6, 804.6, 0, 1.23, False), ('pallet_empty', 457.4, 806.8, 15, 0, False)]
    r += [('rebar_rack', 465.4, 813.0, 90, 0, False), ('formwork_stack', 455.0, 813.6, 0, 0, False),
          ('formwork_stack', 455.0, 813.6, 2, .25, False), ('formwork_stack', 455.0, 813.6, 4, .5, False),
          ('mortar_tub', 457.6, 815.6, 0, 0, False)]
    # Mixing bay: mixer, bag pallets, water IBC; a pickup parked across the lane as cover.
    r += [('cement_mixer', 459.6, 820.6, 30, 0, False), ('cement_bag_pallet', 461.6, 819.2, 0, 0, False),
          ('cement_bag_pallet', 461.6, 819.2, 0, .78, False), ('ibc_tank', 457.4, 820.4, 0, 0, False),
          ('pickup_truck_cream', 455.4, 826.4, 75, 0, False)]
    r += [('rebar_cage', 463.4, 827.0, 90, 0, False), ('rebar_bundle_6m', 465.8, 830.6, 90, 0, False),
          ('scaffold_bundle', 459.4, 832.4, 90, 0, False), ('tool_chest', 456.0, 833.6, 20, 0, True),
          ('rebar_rack', 461.4, 837.0, 0, 0, False)]
    return r


def placements():
    return laydown() + rebar_yard()


def lanes():
    """Extra tracked-earth lanes through the yards (site_tracks.PATHS): the yards' own crossing tyre tracks."""
    return [dict(name='laydown_loop', controls=[(335.0, 771.0), (326.8, 771.4), (326.6, 760.0), (318.6, 759.4),
                                                (318.4, 783.0), (326.6, 783.4), (327.0, 798.0)], width_m=3.4, wheel_strength=.5),
            dict(name='rebar_cross', controls=[(450.5, 818.0), (459.0, 817.0), (468.0, 810.0), (469.8, 800.0)],
                 width_m=3.4, wheel_strength=.5)]


COVER_FULL = {'site_container', 'site_container_rust', 'rolloff_skip_rubble', 'panel_van_sage', 'pickup_truck_cream',
              'rebar_rack', 'site_generator'}


def cover_rows(catalog):
    """(prop, x, y, yaw, size_xy, height, cover) for the diagram: height = top of the stack."""
    tops = {}
    out = []
    for pid, x, y, z, yaw, _ in placements():
        size = catalog[pid]['size_m']
        h = z + size[2]
        key = (round(x, 1), round(y, 1))
        tops[key] = max(tops.get(key, 0), h)
    for pid, x, y, z, yaw, _ in placements():
        size = catalog[pid]['size_m']
        h = tops[(round(x, 1), round(y, 1))]
        cover = 'full' if (h >= 1.6 or pid in COVER_FULL) else ('crouch' if h >= .55 else 'low')
        out.append((pid, x, y, yaw, size[:2], round(h, 2), cover))
    return out
