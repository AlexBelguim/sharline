"""The battle royale's heals as robot maintenance gear (DIRECTION_LOG 41): five small hard-surface models.

  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup -P assets/items/src/build_heals.py

| id (items.ron)   | name           | what it does            | model                                                  |
|------------------|----------------|-------------------------|--------------------------------------------------------|
| field_dressing   | REPAIR PATCH   | repairs one body part   | a bone weld plate with a teal glowing hex core          |
| arc_patch        | SHIELD PATCH   | refills one halo arc    | a curved arc cell (a piece of the halo ring), ice glow  |
| trauma_kit       | REPAIR KIT     | full repair             | a bone and teal hard case, teal repair cross, handle   |
| halo_cell        | SHIELD CELL    | full shield             | a tall caged power cell glowing ice blue               |
| gauze            | SEALANT        | stops leaks (extraction) | a squeeze tube of sealant, amber band and nozzle      |

Repair is teal, shield is ice blue, sealant is amber; bodies are bone, ivory and graphite. Long items lie along Y and
show their display side to -X (the shooter's right, the side the icons look at, as for the guns).
Writes game/assets/models/items/heals/<id>.glb and assets/items/heals/heals.blend.
"""
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import items_lib as L  # noqa: E402


rounded_rect = L.rounded_rect
hexagon = L.hexagon


# ------------------------------------------------------------------------------------------- REPAIR PATCH
def repair_patch():
    n = "HEAL_field_dressing"
    t = 0.014
    parts = [
        L.prism(n + "_plate", rounded_rect(0.110, 0.092, 0.018), t, loc=(0, 0, t / 2), swatch="bone", bev=0.003),
        L.prism(n + "_under", rounded_rect(0.104, 0.086, 0.016), 0.006, loc=(0, 0, -0.002), swatch="graphite"),
        L.ngon_ring(n + "_frame", 0.037, 0.028, 0.007, sides=6, loc=(0, 0, t + 0.0025), swatch="graphite",
                    turn=30),
        L.prism(n + "_core", hexagon(0.0285), 0.0045, loc=(0, 0, t + 0.0012), swatch="teal_glow"),
        # three teal weld seams across the plate, the "repair" read
        L.box(n + "_seam_a", (0.012, 0.070, 0.003), loc=(-0.045, 0, t + 0.0005), swatch="teal"),
        L.box(n + "_seam_b", (0.012, 0.070, 0.003), loc=(0.045, 0, t + 0.0005), swatch="teal"),
        # the amber peel tab at the front corner
        L.prism(n + "_tab", rounded_rect(0.030, 0.022, 0.006), 0.003, loc=(-0.036, -0.050, t - 0.004),
                swatch="amber"),
    ]
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(L.cyl(n + f"_rivet_{sx}{sy}", 0.0045, 0.004, loc=(sx * 0.030, sy * 0.034, t + 0.001),
                               verts=8, swatch="steel"))
    return L.finish(n, parts)


# ------------------------------------------------------------------------------------------- SHIELD PATCH
def shield_patch():
    n = "HEAL_arc_patch"
    R, half = 0.056, 52
    parts = [
        L.arc_band(n + "_arc", R, 0.028, 0.022, -half, half, steps=12, swatch="graphite"),
        L.arc_band(n + "_glow_top", R, 0.014, 0.004, -half + 9, half - 9, loc=(0, 0, 0.011), steps=12,
                   swatch="ice_glow"),
        L.arc_band(n + "_glow_out", R + 0.0135, 0.004, 0.010, -half + 9, half - 9, steps=12, swatch="ice_glow"),
        L.arc_band(n + "_inner", R - 0.012, 0.006, 0.016, -half + 4, half - 4, steps=12, swatch="bone"),
    ]
    for side in (-1, 1):
        a = math.radians(side * half)
        c = (R * math.cos(a), R * math.sin(a), 0)
        tx, ty = -math.sin(a) * side, math.cos(a) * side  # along the arc, outward past its end
        parts.append(L.box(n + f"_cap_{side}", (0.040, 0.014, 0.030), loc=c, rot=(0, 0, math.degrees(a)),
                           swatch="bone", bev=0.003))
        parts.append(L.cyl(n + f"_pin_{side}", 0.0045, 0.012, loc=(c[0] + 0.010 * tx, c[1] + 0.010 * ty, 0),
                           rot=(90, 0, math.degrees(a)), verts=8, swatch="amber"))
    return L.finish(n, parts)


# --------------------------------------------------------------------------------------------- REPAIR KIT
def repair_kit():
    n = "HEAL_trauma_kit"
    Ly, Dx, Hs, Hl = 0.270, 0.150, 0.055, 0.034  # length (Y), depth (X), shell and lid heights
    parts = [
        L.prism(n + "_shell", rounded_rect(Dx, Ly, 0.026), Hs, loc=(0, 0, Hs / 2), swatch="ivory", bev=0.004),
        L.prism(n + "_seam", rounded_rect(Dx - 0.008, Ly - 0.008, 0.023), 0.006, loc=(0, 0, Hs + 0.002),
                swatch="teal_glow"),
        L.prism(n + "_lid", rounded_rect(Dx, Ly, 0.026), Hl, loc=(0, 0, Hs + 0.005 + Hl / 2), swatch="teal",
                bev=0.006, seg=2),
    ]
    top = Hs + 0.005 + Hl
    # corner bumpers
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(L.cyl(n + f"_bump_{sx}{sy}", 0.016, top + 0.004, loc=(sx * (Dx / 2 - 0.012),
                                                                                   sy * (Ly / 2 - 0.012),
                                                                                   (top + 0.004) / 2 - 0.002),
                               verts=12, swatch="graphite", bev=0.004))
    # the carry handle on the lid, along Y
    for sy in (-1, 1):
        parts.append(L.box(n + f"_post_{sy}", (0.018, 0.016, 0.022), loc=(0, sy * 0.050, top + 0.009),
                           swatch="graphite", bev=0.003))
    parts.append(L.box(n + "_grip", (0.020, 0.118, 0.014), loc=(0, 0, top + 0.024), swatch="rubber", bev=0.005,
                       seg=2))
    # the repair cross on the lid top and on the display side (-X)
    parts.append(L.box(n + "_x_top_a", (0.052, 0.016, 0.003), loc=(0.0, 0.088, top + 0.001), swatch="ivory"))
    parts.append(L.box(n + "_x_top_b", (0.016, 0.052, 0.003), loc=(0.0, 0.088, top + 0.001), swatch="ivory"))
    side_x = -Dx / 2 - 0.0012
    parts.append(L.box(n + "_x_side_a", (0.003, 0.046, 0.014), loc=(side_x, -0.060, Hs * 0.5),
                       swatch="teal_glow"))
    parts.append(L.box(n + "_x_side_b", (0.003, 0.014, 0.046), loc=(side_x, -0.060, Hs * 0.5),
                       swatch="teal_glow"))
    parts.append(L.prism(n + "_x_plate", rounded_rect(0.060, 0.060, 0.010), 0.002, axis="X",
                         loc=(side_x + 0.0008, -0.060, Hs * 0.5), swatch="graphite"))
    # amber latches on the display side
    for sy in (0.030, 0.095):
        parts.append(L.box(n + f"_latch_{sy}", (0.008, 0.026, 0.030), loc=(-Dx / 2 - 0.003, sy, Hs + 0.002),
                           swatch="amber", bev=0.002))
    return L.finish(n, parts)


# --------------------------------------------------------------------------------------------- SHIELD CELL
def shield_cell():
    n = "HEAL_halo_cell"
    r, cap = 0.036, 0.026
    core_h = 0.112
    z_core = cap + core_h / 2
    top0 = cap + core_h
    parts = [
        L.cyl(n + "_cap_lo", r, cap, loc=(0, 0, cap / 2), verts=16, swatch="graphite", bev=0.004),
        L.cyl(n + "_band_lo", r + 0.0015, 0.010, loc=(0, 0, cap * 0.55), verts=16, swatch="ice"),
        L.cyl(n + "_core", 0.026, core_h, loc=(0, 0, z_core), verts=16, swatch="ice_glow"),
        L.cyl(n + "_cap_hi", r, cap, loc=(0, 0, top0 + cap / 2), verts=16, swatch="graphite", bev=0.004),
        L.cyl(n + "_contact", 0.013, 0.010, loc=(0, 0, top0 + cap + 0.004), verts=12, swatch="steel", bev=0.002),
        L.torus(n + "_halo", 0.024, 0.0035, loc=(0, 0, top0 + cap + 0.0015), major=20, minor=6,
                swatch="ice_glow"),
        L.cyl(n + "_pin", 0.006, 0.006, loc=(-r - 0.001, 0, cap * 0.5), rot=(0, 90, 0), verts=8, swatch="amber"),
    ]
    for i in range(4):
        a = math.radians(45 + 90 * i)
        parts.append(L.box(n + f"_rib_{i}", (0.011, 0.011, core_h + 0.004),
                           loc=(0.031 * math.cos(a), 0.031 * math.sin(a), z_core), rot=(0, 0, math.degrees(a)),
                           swatch="graphite", bev=0.002))
    for z in (cap + core_h * 0.33, cap + core_h * 0.67):
        parts.append(L.ngon_ring(n + f"_collar_{z:.3f}", r - 0.001, 0.0255, 0.008, sides=16, loc=(0, 0, z),
                                 swatch="slate"))
    return L.finish(n, parts)


# ------------------------------------------------------------------------------------------------- SEALANT
def sealant():
    import bmesh
    from mathutils import Vector  # noqa: F401

    n = "HEAL_gauze"
    r, L0, L1 = 0.019, 0.075, 0.118  # round body to L0, flattening to the crimp at L1 (along +Y)
    bm = bmesh.new()
    rings = []
    seg = 14
    stations = [0.0, 0.025, 0.05, L0, 0.090, 0.104, L1]
    for y in stations:
        k = 0.0 if y <= L0 else (y - L0) / (L1 - L0)
        k = k * k * (3 - 2 * k)
        a = r * (1 - k) + 0.027 * k
        b = r * (1 - k) + 0.0035 * k
        rings.append([bm.verts.new((a * math.cos(2 * math.pi * i / seg), y, b * math.sin(2 * math.pi * i / seg)))
                      for i in range(seg)])
    for j in range(len(rings) - 1):
        for i in range(seg):
            k = (i + 1) % seg
            bm.faces.new((rings[j][i], rings[j][k], rings[j + 1][k], rings[j + 1][i]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    body = L._obj(n + "_tube", bm)
    L.smooth(body, 60)
    L.sw(body, "ivory")
    parts = [
        body,
        # the amber label band
        L.cyl(n + "_band", r + 0.0008, 0.030, loc=(0, 0.040, 0), rot=(90, 0, 0), verts=seg, swatch="amber"),
        # the crimp seal at the flat end
        L.box(n + "_crimp", (0.058, 0.012, 0.006), loc=(0, L1 + 0.004, 0), swatch="bone", bev=0.0015),
        # shoulder, ribbed cap and nozzle toward -Y
        L.lathe(n + "_shoulder", [(0, 0.0), (r, 0.0), (0.009, 0.011), (0, 0.011)], loc=(0, 0, 0),
                rot=(90, 0, 0), steps=seg, swatch="ivory"),
        L.cyl(n + "_cap", 0.0115, 0.020, loc=(0, -0.021, 0), rot=(90, 0, 0), verts=12, swatch="graphite",
              bev=0.002),
        L.cyl(n + "_nozzle", 0.006, 0.016, loc=(0, -0.039, 0), rot=(90, 0, 0), verts=10, r2=0.0025,
              swatch="amber"),
    ]
    for i in range(3):
        parts.append(L.cyl(n + f"_rib_{i}", 0.0125, 0.0025, loc=(0, -0.014 - 0.006 * i, 0), rot=(90, 0, 0),
                           verts=12, swatch="slate"))
    # a teal leak-stop drop glyph on the band, display side (-X)
    parts.append(L.lathe(n + "_drop", [(0, -0.008), (0.005, -0.004), (0.0045, 0.0), (0.0025, 0.004), (0, 0.008)],
                         loc=(-r - 0.0008, 0.040, 0), rot=(0, 90, 0), steps=8, swatch="graphite"))
    return L.finish(n, parts)


def main():
    L.reset()
    out = os.path.join(L.GAME_MODELS, "heals")
    for build, item in ((repair_patch, "field_dressing"), (shield_patch, "arc_patch"), (repair_kit, "trauma_kit"),
                        (shield_cell, "halo_cell"), (sealant, "gauze")):
        root, _meshes = build()
        L.export_glb(root, os.path.join(out, f"{item}.glb"))
        col = L.collection(item)
        for o in [root] + list(root.children_recursive):
            for c in list(o.users_collection):
                c.objects.unlink(o)
            col.objects.link(o)
        col.hide_viewport = False
    L.save_blend(os.path.join(L.SRC_BLENDS, "heals", "heals.blend"))


if __name__ == "__main__":
    main()
