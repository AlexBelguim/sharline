"""The throwables (DIRECTION_LOG 41): one model each, good enough for the ground, the hand and flight.

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/items/src/build_throwables.py

| kind    | model                                                                                              |
|---------|----------------------------------------------------------------------------------------------------|
| Smoke   | a grey-green canister (throwable_fx.ron smoke_color) with a white band, vented cap, spoon, amber pin |
| Molotov | a brown glass fuel bottle with red tape with a cloth rag at the neck; the lit rag is its own node `_Flame` (hidden on the ground) |
| Grenade | the kill streak's hand grenade: an olive egg with an amber band, spoon and pin                     |
| Emp     | a gunmetal puck with an electric blue glowing rim ring and core dome (throwable_fx.ron emp colours) |
| Gas     | a squat acid-green canister with a domed valve top, a hazard band and glowing nanite slits         |
| (40 mm) | the launcher's 40 mm round in flight (not an item): brass case, olive nose, glowing amber base     |

The link spike keeps its own models (models/weapons/link_spike/). Each stands on Z = 0; item_visuals.ron carries its centre
height so the hand and the flight turn it about its middle. Writes game/assets/models/items/throwables/<kind>.glb and
assets/items/throwables/throwables.blend.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import items_lib as L  # noqa: E402


def spoon_and_pin(n, z_top, r_body, x_side=-1):
    """A spoon lever running from the fuse head down the -X side, and an amber pull ring on the +X side."""
    parts = [
        L.box(n + "_spoon_top", (0.022, 0.011, 0.0035), loc=(x_side * 0.010, 0, z_top + 0.010), swatch="steel"),
        L.box(n + "_spoon", (0.0035, 0.011, 0.060), loc=(x_side * (r_body + 0.004), 0, z_top - 0.020),
              rot=(0, x_side * -6, 0), swatch="steel"),
        L.torus(n + "_pin", 0.009, 0.0022, loc=(-x_side * 0.016, 0, z_top + 0.012), rot=(90, 0, 0), major=14,
                minor=6, swatch="amber"),
    ]
    return parts


def smoke():
    n = "THROW_smoke"
    r, h = 0.032, 0.105
    parts = [
        L.cyl(n + "_body", r, h, loc=(0, 0, h / 2), verts=18, swatch="smoke", bev=0.003),
        L.cyl(n + "_band", r + 0.0006, 0.020, loc=(0, 0, h * 0.62), verts=18, swatch="white_paint"),
        L.cyl(n + "_foot", r + 0.0008, 0.008, loc=(0, 0, 0.006), verts=18, swatch="graphite"),
        L.cyl(n + "_cap", r - 0.002, 0.016, loc=(0, 0, h + 0.008), verts=18, swatch="graphite", bev=0.003),
        L.cyl(n + "_vent", 0.020, 0.003, loc=(0, 0, h + 0.016), verts=16, swatch="rubber"),
        L.box(n + "_fuse", (0.020, 0.020, 0.014), loc=(0, 0, h + 0.022), swatch="slate", bev=0.002),
    ]
    for i in range(6):
        a = math.radians(30 + 60 * i)
        parts.append(L.box(n + f"_hole_{i}", (0.006, 0.004, 0.006), loc=(r * 0.93 * math.cos(a), r * 0.93 * math.sin(a),
                                                                          h + 0.008),
                           rot=(0, 0, math.degrees(a)), swatch="rubber"))
    parts += spoon_and_pin(n, h + 0.016, r)
    return L.finish(n, parts)


def molotov():
    n = "THROW_molotov"
    prof = [(0, 0), (0.030, 0), (0.034, 0.006), (0.035, 0.100), (0.031, 0.125), (0.016, 0.145), (0.0125, 0.155),
            (0.0125, 0.188), (0.0148, 0.190), (0.0148, 0.197), (0, 0.197)]
    parts = [
        L.lathe(n + "_bottle", prof, steps=16, swatch="glass_amber"),
        L.cyl(n + "_tape", 0.0354, 0.016, loc=(0, 0, 0.060), verts=16, swatch="red"),
        L.cyl(n + "_wrap", 0.0168, 0.026, loc=(0, 0, 0.170), verts=12, swatch="tan_cloth", bev=0.002),
        L.box(n + "_tail", (0.006, 0.020, 0.045), loc=(-0.020, 0, 0.150), rot=(0, 22, 0), swatch="tan_cloth",
              bev=0.002),
        L.cyl(n + "_wick", 0.0065, 0.034, loc=(0.002, 0, 0.212), rot=(0, 12, 0), verts=8, swatch="tan_cloth",
              r2=0.0045),
    ]
    flame = L.lathe(n + "_flame", [(0, 0), (0.011, 0.007), (0.010, 0.018), (0.005, 0.030), (0, 0.040)],
                    loc=(0.005, 0, 0.224), rot=(0, 12, 0), steps=10, swatch="fire_glow")
    return L.finish(n, parts, {"Flame": (flame, L.atlas_material())})


def grenade():
    n = "THROW_grenade"
    prof = [(0, 0), (0.017, 0.002), (0.026, 0.014), (0.030, 0.034), (0.027, 0.055), (0.018, 0.068), (0.011, 0.073),
            (0, 0.073)]
    parts = [
        L.lathe(n + "_body", prof, steps=18, swatch="olive"),
        L.cyl(n + "_band", 0.0304, 0.009, loc=(0, 0, 0.034), verts=18, swatch="amber"),
        L.cyl(n + "_groove_a", 0.0293, 0.0025, loc=(0, 0, 0.022), verts=18, swatch="graphite"),
        L.cyl(n + "_groove_b", 0.0285, 0.0025, loc=(0, 0, 0.049), verts=18, swatch="graphite"),
        L.cyl(n + "_fuse", 0.0095, 0.016, loc=(0, 0, 0.079), verts=12, swatch="graphite", bev=0.002),
        L.box(n + "_head", (0.018, 0.016, 0.010), loc=(0, 0, 0.090), swatch="slate", bev=0.002),
    ]
    parts += spoon_and_pin(n, 0.084, 0.026)
    return L.finish(n, parts)


def emp():
    n = "THROW_emp"
    prof = [(0, 0), (0.036, 0), (0.042, 0.006), (0.042, 0.022), (0.036, 0.030), (0.015, 0.034), (0, 0.034)]
    parts = [
        L.lathe(n + "_puck", prof, steps=20, swatch="emp_body"),
        L.torus(n + "_ring", 0.0425, 0.0036, loc=(0, 0, 0.014), major=24, minor=6, swatch="emp_glow"),
        L.lathe(n + "_core", [(0, 0), (0.015, 0), (0.013, 0.008), (0.007, 0.013), (0, 0.0145)], loc=(0, 0, 0.033),
                steps=14, swatch="emp_glow"),
        L.cyl(n + "_button", 0.006, 0.006, loc=(-0.043, 0, 0.014), rot=(0, 90, 0), verts=10, swatch="amber"),
    ]
    for i in range(3):
        a = math.radians(60 + 120 * i)
        parts.append(L.box(n + f"_fin_{i}", (0.016, 0.007, 0.012), loc=(0.026 * math.cos(a), 0.026 * math.sin(a),
                                                                         0.036),
                           rot=(0, 0, math.degrees(a)), swatch="graphite", bev=0.0015))
    return L.finish(n, parts)


def gas():
    n = "THROW_gas"
    r, h = 0.033, 0.085
    parts = [
        L.cyl(n + "_body", r, h, loc=(0, 0, h / 2), verts=18, swatch="gas", bev=0.003),
        L.cyl(n + "_hazard", r + 0.0006, 0.012, loc=(0, 0, 0.014), verts=18, swatch="yellow"),
        L.lathe(n + "_dome", [(0, 0), (r, 0), (0.030, 0.012), (0.018, 0.022), (0, 0.025)], loc=(0, 0, h - 0.001),
                steps=18, swatch="graphite"),
        L.cyl(n + "_valve", 0.006, 0.016, loc=(0, 0, h + 0.030), verts=10, swatch="steel"),
        L.box(n + "_handle", (0.006, 0.030, 0.005), loc=(0, 0, h + 0.040), swatch="amber", bev=0.0015),
    ]
    for i, a_deg in enumerate((-50, 0, 50)):
        a = math.radians(180 + a_deg)  # around the -X side, the side the icon shows
        parts.append(L.box(n + f"_slit_{i}", (0.003, 0.010, 0.048), loc=(r * math.cos(a), r * math.sin(a), 0.052),
                           rot=(0, 0, math.degrees(a)), swatch="gas_glow"))
    return L.finish(n, parts)


def round_40mm():
    n = "THROW_grenade_40mm"
    parts = [
        L.cyl(n + "_case", 0.020, 0.045, loc=(0, 0, 0.0245), verts=16, swatch="brass", bev=0.0015),
        L.cyl(n + "_rim", 0.0215, 0.004, loc=(0, 0, 0.004), verts=16, swatch="brass"),
        L.cyl(n + "_glow", 0.012, 0.002, loc=(0, 0, 0.001), verts=12, swatch="amber_glow"),
        L.lathe(n + "_nose", [(0, 0), (0.020, 0), (0.0195, 0.012), (0.016, 0.030), (0.008, 0.042), (0, 0.045)],
                loc=(0, 0, 0.047), steps=16, swatch="olive"),
        L.cyl(n + "_ring", 0.0203, 0.0045, loc=(0, 0, 0.053), verts=16, swatch="yellow"),
    ]
    return L.finish(n, parts)


def main():
    L.reset()
    out = os.path.join(L.GAME_MODELS, "throwables")
    for build, name in ((smoke, "smoke"), (molotov, "molotov"), (grenade, "grenade"), (emp, "emp"), (gas, "gas"),
                        (round_40mm, "grenade_40mm")):
        root, _m = build()
        L.export_glb(root, os.path.join(out, f"{name}.glb"))
        col = L.collection(name)
        for o in [root] + list(root.children_recursive):
            for c in list(o.users_collection):
                c.objects.unlink(o)
            col.objects.link(o)
    L.save_blend(os.path.join(L.SRC_BLENDS, "throwables", "throwables.blend"))


if __name__ == "__main__":
    main()
