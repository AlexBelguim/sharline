"""Loose rounds as ammo boxes (DIRECTION_LOG 41): one family, one box per weapon class.

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/items/src/build_ammo.py

Every box is a dark olive caddy with the class's rounds standing in a dark foam top, so the tips tell the class: small
pointed (pistol 5.7), round nose (SMG 9 mm), wide flat nose (hand cannon .50), slim pointed (light assault), pointed
(assault rifle 5.56), big pointed (heavy assault), long pointed in two rows (DMR), red shotgun hulls, long rifle rounds
lying in a tray (bolt sniper .338) and domed 40 mm grenades (launcher).

Variants are not separate meshes:
- `<NAME>_Band` wraps the box in the material M_Item_AmmoBand; the game tints its base colour per ammo type
  (item_visuals.ron `rounds.kinds`: the UI's ammo chip colours);
- `<NAME>_Pip_1`, `_Pip_2`, `_Pip_3` are the tier pips on a graphite tag on both long sides; show the first `tier`.
Writes game/assets/models/items/ammo/ammo_<class>.glb and assets/items/ammo/ammo.blend.
"""
import math
import os
import sys

import bpy

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import items_lib as L  # noqa: E402

rounded_rect = L.rounded_rect

# class: (box x, y, z), (rounds across x, along y), case radius, tip, tip length, neck length
SPECS = {
    "pistol": ((0.058, 0.080, 0.042), (3, 4), 0.0042, "pointed", 0.010, 0.004),
    "smg": ((0.062, 0.084, 0.044), (3, 4), 0.0050, "round", 0.009, 0.004),
    "hand_cannon": ((0.066, 0.090, 0.050), (2, 3), 0.0080, "flat", 0.011, 0.005),
    "light_assault": ((0.060, 0.100, 0.052), (3, 5), 0.0045, "pointed", 0.013, 0.005),
    "assault_rifle": ((0.066, 0.110, 0.056), (3, 5), 0.0052, "pointed", 0.015, 0.006),
    "heavy_assault": ((0.074, 0.118, 0.062), (3, 4), 0.0064, "pointed", 0.018, 0.007),
    "dmr": ((0.050, 0.112, 0.066), (2, 5), 0.0058, "long", 0.021, 0.008),
    "shotgun": ((0.072, 0.098, 0.056), (3, 4), 0.0095, "shell", 0.013, 0.0),
    "bolt_sniper": ((0.072, 0.150, 0.032), (4, 1), 0.0072, "lying", 0.030, 0.0),
    "launcher": ((0.088, 0.130, 0.058), (2, 3), 0.0190, "dome", 0.022, 0.006),
}


def tip_profile(kind, r, L_):
    if kind == "round":
        return [(0, 0), (r * 0.92, 0), (r * 0.90, L_ * 0.35), (r * 0.62, L_ * 0.80), (r * 0.25, L_ * 0.97), (0, L_)]
    if kind == "flat":
        return [(0, 0), (r * 0.95, 0), (r * 0.90, L_ * 0.45), (r * 0.62, L_), (0, L_)]
    if kind == "dome":
        return [(0, 0), (r, 0), (r * 0.98, L_ * 0.30), (r * 0.82, L_ * 0.70), (r * 0.42, L_ * 0.95), (0, L_)]
    # pointed / long
    return [(0, 0), (r * 0.92, 0), (r * 0.86, L_ * 0.35), (r * 0.50, L_ * 0.78), (0, L_)]


def band_and_pips(n, bx, by, bz, z0, z1):
    """The type band (a slightly larger shell around the box) and the tier pips on graphite tags on both long sides."""
    band = L.prism(n + "_band", rounded_rect(bx + 0.0026, by + 0.0026, min(bx, by) * 0.14 + 0.0013), z1 - z0,
                   loc=(0, 0, (z0 + z1) / 2))
    zc = (z0 + z1) / 2
    tag_h = min(0.013, (z1 - z0) * 0.8)
    tags = []
    pips = {1: [], 2: [], 3: []}
    for side in (-1, 1):
        x_tag = side * (bx / 2 + 0.0013 + 0.0018)
        tags.append(L.box(n + f"_tag_{side}", (0.0036, 0.033, tag_h), loc=(x_tag, 0, zc), swatch="graphite",
                          bev=0.0008))
        for t in (1, 2, 3):
            y = (0.0095, 0.0, -0.0095)[t - 1] * (-side)  # pip 1 on the picture's left from either side
            pips[t].append(L.box(n + f"_pip_{t}_{side}", (0.0022, 0.0068, tag_h * 0.55),
                                 loc=(x_tag + side * 0.0024, y, zc), swatch="white_paint"))
    pip_objs = {}
    for t, objs in pips.items():
        bpy.ops.object.select_all(action="DESELECT")
        for o in objs:
            L.apply_all(o)
            o.select_set(True)
        bpy.context.view_layer.objects.active = objs[0]
        bpy.ops.object.join()
        j = bpy.context.view_layer.objects.active
        j["swatch"] = "white_paint"
        pip_objs[t] = j
    return band, tags, pip_objs


def caddy(cls):
    (bx, by, bz), (nx, ny), r, tip, tip_len, neck = SPECS[cls]
    n = f"AMMO_{cls}"
    body_sw = "olive"  # dark enough that every band colour (bone, ice, sand too) stands out
    parts = [
        L.prism(n + "_body", rounded_rect(bx, by, min(bx, by) * 0.14), bz, loc=(0, 0, bz / 2), swatch=body_sw,
                bev=0.002),
        L.prism(n + "_foam", rounded_rect(bx - 0.007, by - 0.007, min(bx, by) * 0.10), 0.003,
                loc=(0, 0, bz + 0.0006), swatch="foam"),
    ]
    top = bz + 0.002
    steps = 8 if r < 0.007 else 12
    if tip == "lying":
        # long rifle rounds lying side by side along Y in the tray, half sunk, tips toward -Y
        pitch = (bx - 0.012) / nx
        for i in range(nx):
            x = -(bx - 0.012) / 2 + pitch * (i + 0.5)
            zc = top + r * 0.35
            parts.append(L.cyl(n + f"_case_{i}", r, 0.080, loc=(x, 0.022, zc), rot=(90, 0, 0), verts=steps,
                               swatch="brass"))
            parts.append(L.cyl(n + f"_shoulder_{i}", r, 0.010, loc=(x, -0.023, zc), rot=(90, 0, 0), verts=steps,
                               r2=r * 0.55, swatch="brass"))
            parts.append(L.lathe(n + f"_tip_{i}", tip_profile("pointed", r * 0.55, tip_len), loc=(x, -0.028, zc),
                                 rot=(90, 0, 0), steps=steps, swatch="copper"))
    else:
        px = (bx - 0.010) / nx
        py = (by - 0.010) / ny
        for i in range(nx):
            for j in range(ny):
                x = -(bx - 0.010) / 2 + px * (i + 0.5)
                y = -(by - 0.010) / 2 + py * (j + 0.5)
                if tip == "shell":
                    prof = [(0, 0), (r, 0), (r, tip_len * 0.82), (r * 0.78, tip_len), (0, tip_len * 0.94)]
                    parts.append(L.lathe(n + f"_hull_{i}_{j}", prof, loc=(x, y, top - 0.001), steps=steps,
                                         swatch="shell_red"))
                    continue
                parts.append(L.cyl(n + f"_neck_{i}_{j}", r, neck, loc=(x, y, top + neck / 2 - 0.001), verts=steps,
                                   swatch="brass", cap=False))
                tip_sw = "olive" if tip == "dome" else "copper"
                parts.append(L.lathe(n + f"_tip_{i}_{j}", tip_profile(tip, r, tip_len),
                                     loc=(x, y, top + neck - 0.001), steps=steps, swatch=tip_sw))
                if tip == "dome":
                    parts.append(L.cyl(n + f"_ring_{i}_{j}", r * 1.01, 0.0035, loc=(x, y, top + neck + 0.004),
                                       verts=steps, swatch="yellow"))
    band, tags, pips = band_and_pips(n, bx, by, bz, bz * 0.22, bz * 0.60)
    parts += tags
    extras = {"Band": (band, L.band_material())}
    atlas = L.atlas_material()
    for t, o in pips.items():
        extras[f"Pip_{t}"] = (o, atlas)
    return L.finish(n, parts, extras)


def main():
    L.reset()
    out = os.path.join(L.GAME_MODELS, "ammo")
    for cls in SPECS:
        root, _m = caddy(cls)
        L.export_glb(root, os.path.join(out, f"ammo_{cls}.glb"))
        col = L.collection(cls)
        for o in [root] + list(root.children_recursive):
            for c in list(o.users_collection):
                c.objects.unlink(o)
            col.objects.link(o)
    L.save_blend(os.path.join(L.SRC_BLENDS, "ammo", "ammo.blend"))


if __name__ == "__main__":
    main()
