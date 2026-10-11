"""Library props, round 2 (2026-10-11): loot boxes, playground, garden beds and roses, street poles and pylons.

  blender -b --factory-startup -P assets/props/rebuilds/build_round2.py [-- --only id,id]

The second-pass rebuilds (build_rebuilds.py) set the quality bar (DIRECTION_LOG 21): real parts with depth, the v3
palette and textures, abandoned touches. This builder shares their helpers and pipeline (build_library.save_prop:
glb, lod1, collision.json, metadata, the catalog entry merged in place by id). Existing ids keep their footprint where
a map places them (garage_cabinet, hedge_frame, pergola, raised_planter, utility_pole).

- Loot boxes (containers, 03_LOOT_CONTAINERS): lids cracked 7-8 deg on the real back hinge, drawers out 3-5 cm, each
  movable part an OPEN_* with its COL_ and a LOOT_SLOT_n inside. ammo_crate, weapon_case, weapon_crate, toolbox,
  gang_box, metal_crate, garage_cabinet, and the new tool_chest.
- Playground (garden, tag 'playground'): playground_set, see_saw, roundabout, spring_rider, spring_rider_car,
  climbing_dome, monkey_bars, basket_swing, sandpit, play_tower, safety_tiles_2m. Faded paint, a swing hanging by one
  chain, leaf litter.
- Garden: raised_green_bed, raised_planter, raised_bed_sleeper, raised_bed_steel, raised_bed_brick; rose_bush_small,
  rose_bush, rose_bush_large, rose_arch, trellis_panel_roses, hedge_frame_roses; arbour, pergola, hedge_frame. Plants
  are FOL_ volumes (material M_V3_FoliageProxy*, properties foliage / density / tint) that the game dresses with its
  leaf cards, with foliage COL_ volumes; roses are modelled blooms set into the leaf surface.
- Street: utility_pole (wire attach at the pole top, Z 6.4, where the core map's wires end), utility_pole_transformer
  and utility_pylon (service pad top Z 4.0, zipline anchor at +X Z 6.3). Wire points are POLE_SOCKET_* empties.
"""
import json
import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "assets/maps/showhome_v3"))
import common as C  # noqa: E402
import build_library as BL  # noqa: E402
import build_rebuilds as RB  # noqa: E402
from build_rebuilds import BOX_FACES, addmat, at, box, box_corners, colbox, cyl, finish_mesh, lathe, obox, prism  # noqa

AMC = ROOT / "assets/props/ammocan/textures"


# ============================================================================================== helpers
def amc_material(key, name, phys, repeat=.6, tint=None):
    """The approved ammo can's painted textures (basecolor + ORM + flat normal), tiled every `repeat` metres."""
    m = bpy.data.materials.new("M_V3_" + name)
    m.use_nodes = True
    nt = m.node_tree
    bs = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    t = nt.nodes.new("ShaderNodeTexImage")
    t.image = bpy.data.images.load(str(AMC / f"AMC_{key}_basecolor.png"), check_existing=True)
    if tint:
        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs[0].default_value = 1
        mix.inputs[7].default_value = (*tint, 1)
        nt.links.new(t.outputs["Color"], mix.inputs[6])
        nt.links.new(mix.outputs[2], bs.inputs["Base Color"])
    else:
        nt.links.new(t.outputs["Color"], bs.inputs["Base Color"])
    o = nt.nodes.new("ShaderNodeTexImage")
    o.image = bpy.data.images.load(str(AMC / f"AMC_{key}_orm.png"), check_existing=True)
    o.image.colorspace_settings.name = "Non-Color"
    sep = nt.nodes.new("ShaderNodeSeparateColor")
    nt.links.new(o.outputs["Color"], sep.inputs["Color"])
    nt.links.new(sep.outputs["Green"], bs.inputs["Roughness"])
    nt.links.new(sep.outputs["Blue"], bs.inputs["Metallic"])
    m["phys"] = phys
    m["repeat_m"] = repeat
    BL.M[name] = m
    return m


def texmat(key, name, phys, image, tint, rough=.7, repeat=1.0):
    BL.M[key] = BL.tex_material(name, phys, image, tint, rough, repeat)
    return BL.M[key]


def join(objs, name):
    objs = [o for o in objs if o is not None]
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    ob = bpy.context.view_layer.objects.active
    ob.name = name
    ob.data.name = name
    if "collision" in ob.keys():
        del ob["collision"]
    return ob


def attach(part, cols, pivot):
    """Collision made in the closed root frame rides on a moving part whose origin is `pivot`."""
    for c in cols:
        c.parent = part
        c.matrix_parent_inverse = Matrix.Identity(4)
        c.location = -Vector(pivot)


def lid(parts, pivot, cols, ajar=-7.0, name="0", min_deg=-105):
    """A lid hinged on its back edge (axis X through `pivot`), exported cracked open (front up)."""
    ob = join(parts, "Lid")
    ob = BL.movable(ob, name, "OPEN_LID", tuple(pivot), RB.R, axis="X", max_deg=0, ajar=ajar, min_deg=min_deg)
    attach(ob, cols, pivot)
    return ob


def drawer(parts, n, ajar, travel, cols, slot_pos, slot_index=None):
    ob = join(parts, "Drawer")
    ob = BL.movable(ob, str(n), "OPEN_DRAWER", (0, 0, 0), RB.R, axis="-Y", ajar=ajar, travel=travel)
    attach(ob, cols, (0, 0, 0))
    BL.slot(ob, slot_pos, n if slot_index is None else slot_index)
    return ob


def bar(name, a, b, w, mat, col=None):
    """A square bar from a to b (C.bar), optionally with a convex collision beam."""
    ob = C.bar(name, a, b, w, BL.M[mat], RB.R, collision=bool(col))
    if col and ob.get("collision"):
        co = bpy.data.objects[ob["collision"]]
        co["phys"] = col if isinstance(col, str) else BL.M[mat]["phys"]
    return ob


def tube(name, a, b, r, mat, verts=8, col=None):
    """A round tube between two points (cylinder rotated onto a-b)."""
    a, b = Vector(a), Vector(b)
    d = b - a
    q = d.to_track_quat("Z", "Y")
    m = Matrix.Translation((a + b) / 2) @ q.to_matrix().to_4x4()
    ob = cyl(name, r, d.length, (0, 0, 0), mat, "Z", verts, mtx=m)
    if col:
        hw = r * .9
        corners = [m @ Vector((x * hw, y * hw, z * d.length / 2)) for z in (-1, 1) for y in (-1, 1) for x in (-1, 1)]
        vs = [tuple(corners[i]) for i in (0, 1, 3, 2, 4, 5, 7, 6)]
        co = C.col_mesh(name, vs, BOX_FACES, col if isinstance(col, str) else BL.M[mat]["phys"])
        co.parent = RB.R
    return ob


def leaves(n, area, seed, z=0.0, mats=("leaf_brown", "leaf_ochre"), avoid=None):
    """Leaf litter: small flat blades scattered over `area` (x0, y0, x1, y1) at height z (not inside `avoid`)."""
    rng = random.Random(seed)
    out = []
    for k in range(n):
        x, y = rng.uniform(area[0], area[2]), rng.uniform(area[1], area[3])
        if avoid and avoid[0] - .06 < x < avoid[2] + .06 and avoid[1] - .06 < y < avoid[3] + .06:
            continue
        w = rng.uniform(.035, .06)
        out.append(prism("Leaf", [(-w, 0), (0, -w * .55), (w, 0), (0, w * .55)], "Z", z + .001, z + .004,
                         rng.choice(mats), mtx=at((x, y, 0), rng.uniform(0, 180))))
    return out


def common_mats():
    addmat("toolred", "ToolRed", "sheet_metal", "truck_paint_white", (.62, .11, .07), rough=.5)
    addmat("charcoal", "CharcoalSteel", "sheet_metal", "truck_paint_white", (.10, .105, .11), rough=.5)
    addmat("olivepaint", "OlivePaint", "sheet_metal", "truck_paint_white", (.25, .30, .17), rough=.6)
    texmat("polymer", "CasePolymer", "plastic", "polymer_stipple.png", (.11, .12, .11), .6, .5)
    texmat("rope", "Rope", "fabric", "fabric_soft.png", (.45, .38, .26), .9, .3)
    addmat("olivewood", "CrateOliveWood", "wood_thin", "picket_wood_white", (.33, .40, .22), rough=.75)
    addmat("rawwood", "CrateRawWood", "wood_thin", "timber_pallets", (1.0, .92, .80), rough=.8)
    addmat("foam", "CaseFoam", "fabric", None, (.045, .047, .05), rough=.95)
    addmat("ochre", "OchreMark", "sheet_metal", None, (.70, .50, .12), rough=.55)
    addmat("bone", "BoneMark", "sheet_metal", None, (.62, .60, .54), rough=.55)
    addmat("leaf_brown", "LeafBrown", "foliage_thin", None, (.30, .17, .06), rough=.9)
    addmat("leaf_ochre", "LeafOchre", "foliage_thin", None, (.48, .32, .08), rough=.9)
    amc_material("Olive_Paint", "AmmoOlive", "sheet_metal", .55)
    amc_material("Lid_Paint", "AmmoOliveLid", "sheet_metal", .55)


# ============================================================================================== loot boxes
def build_ammo_crate():
    """An olive-painted wooden ammunition crate: three-board walls with corner cleats, rope beckets on the ends, a
    board lid on cleats hinged at the back and cracked open, steel hasps, a yellow ammo band and a blank plate."""
    W, D, H, t = .62, .40, .34, .022
    hw, hd = W / 2, D / 2
    sk = .035                                     # skids
    for y in (-hd + .06, hd - .06):
        box("Skid", (-hw - .01, y - .03, 0), (hw + .01, y + .03, sk), "rawwood", .004, col="wood_thin")
    z0 = sk
    hz = (H - z0) / 3
    for k in range(3):
        za, zb = z0 + k * hz + .003, z0 + (k + 1) * hz - .003
        for sy in (-1, 1):
            ya, yb = sorted((sy * hd, sy * (hd - t)))
            box("Board", (-hw + t, ya, za), (hw - t, yb, zb), "olivewood", .0)
        for sx in (-1, 1):
            xa, xb = sorted((sx * hw, sx * (hw - t)))
            box("Board", (xa, -hd, za), (xb, hd, zb), "olivewood", .0)
    box("Floor", (-hw + t, -hd + t, z0), (hw - t, hd - t, z0 + .015), "rawwood", .0)
    box("Floor_Liner", (-hw + t + .002, -hd + t + .002, z0 + .015), (hw - t - .002, hd - t - .002, z0 + .019), "lining", .0)
    # cleats: vertical on the ends' corners, horizontal top and bottom bands on front and back
    for sx in (-1, 1):
        for sy in (-1, 1):
            xa, xb = sorted((sx * (hw + .018), sx * hw))
            ya, yb = sorted((sy * hd, sy * (hd - .06)))
            box("Cleat", (xa, ya, z0), (xb, yb, H - .004), "olivewood", .003)
    for sy in (-1, 1):
        ya, yb = sorted((sy * (hd + .016), sy * hd))
        for za, zb in ((z0, z0 + .05), (H - .05, H - .004)):
            box("Band", (-hw, ya, za), (hw, yb, zb), "olivewood", .003)
    for sx in (-1, 1):
        xa, xb = sorted((sx * (hw + .018), sx * hw))
        # rope becket: two wooden blocks and a rope grip between them
        for y in (-.07, .07):
            box("Becket", (min(xa, xb) - (0 if sx < 0 else 0), y - .02, H - .13), (max(xa, xb), y + .02, H - .09),
                "olivewood", .003)
        bx = sx * (hw + .03)
        tube("Rope", (bx, -.085, H - .11), (bx, .085, H - .11), .012, "rope", 6)
        for y in (-.07, .07):
            tube("Rope", (sx * (hw + .018), y, H - .11), (bx, y * 1.15, H - .11), .011, "rope", 6)
    # the yellow ammo band and a blank plate on the front (stencil-free)
    yf = -hd - .016
    box("Ammo_Band", (-hw + .07, -hd - .002, z0 + .09), (hw - .07, -hd, z0 + .12), "ochre", .0)
    box("Plate", (-.09, -hd - .003, H - .17), (.09, -hd, H - .11), "bone", .001)
    box("Staple", (-.012, -hd - .03, H - .075), (.012, -hd, H - .055), "steel", .002)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        colbox("Wall", (-hw, ya, z0), (hw, yb, H), "wood_thin")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        colbox("Wall", (xa, -hd, z0), (xb, hd, H), "wood_thin")
    colbox("Floor", (-hw, -hd, 0), (hw, hd, z0 + .015), "wood_thin")
    # lid: three boards on two cleats and an edge frame; hasp plate on its front; strap hinges at the back
    lt = .022
    parts = []
    for k in range(3):
        ya = -hd - .02 + k * (D + .04) / 3 + .002
        yb = -hd - .02 + (k + 1) * (D + .04) / 3 - .002
        parts.append(box("Lid_Board", (-hw - .02, ya, H), (hw + .02, yb, H + lt), "olivewood", .002))
    for x in (-hw + .08, hw - .08):
        parts.append(box("Lid_Cleat", (x - .03, -hd + .005, H + lt), (x + .03, hd - .005, H + lt + .02), "olivewood", .003))
    parts.append(box("Lid_Hasp", (-.02, -hd - .026, H - .05), (.02, -hd - .02, H + lt), "steel", .002))
    for x in (-.17, .17):
        parts.append(box("Lid_Hinge", (x - .03, hd - .09, H + lt), (x + .03, hd + .02, H + lt + .004), "steel", .0))
    pivot = Vector((0, hd + .02, H))
    lc = colbox("Lid", (-hw - .02, -hd - .02, H), (hw + .02, hd + .02, H + lt + .02), "wood_thin")
    lid(parts, pivot, [lc], ajar=-7)
    for x in (-.17, .17):
        box("Hinge_Leaf", (x - .025, hd, H - .07), (x + .025, hd + .004, H), "steel", .0)
    BL.slot(RB.R, (0, 0, z0 + .05))


def build_weapon_crate():
    """A long olive military rifle crate: planked walls with three cleats a side, rope handles on the ends, a board lid
    on three cleats cracked open on its back hinges, two hasps, a white band and blank plate; rifle saddles inside."""
    W, D, H, t = 1.20, .44, .32, .022
    hw, hd = W / 2, D / 2
    sk = .035
    for y in (-hd + .07, hd - .07):
        box("Skid", (-hw - .01, y - .035, 0), (hw + .01, y + .035, sk), "rawwood", .004, col="wood_thin")
    z0 = sk
    hz = (H - z0) / 2
    for k in range(2):
        za, zb = z0 + k * hz + .003, z0 + (k + 1) * hz - .003
        for sy in (-1, 1):
            ya, yb = sorted((sy * hd, sy * (hd - t)))
            box("Board", (-hw + t, ya, za), (hw - t, yb, zb), "olivewood", .0)
        for sx in (-1, 1):
            xa, xb = sorted((sx * hw, sx * (hw - t)))
            box("Board", (xa, -hd, za), (xb, hd, zb), "olivewood", .0)
    box("Floor", (-hw + t, -hd + t, z0), (hw - t, hd - t, z0 + .015), "rawwood", .0)
    box("Floor_Liner", (-hw + t + .002, -hd + t + .002, z0 + .015), (hw - t - .002, hd - t - .002, z0 + .019), "lining", .0)
    for sy in (-1, 1):
        ya, yb = sorted((sy * (hd + .018), sy * hd))
        for x in (-hw + .04, 0, hw - .04):
            box("Cleat", (x - .035, ya, z0), (x + .035, yb, H - .004), "olivewood", .003)
    for sx in (-1, 1):
        xa, xb = sorted((sx * (hw + .018), sx * hw))
        box("End_Cleat", (xa, -hd, H - .06), (xb, hd, H - .004), "olivewood", .003)
        bx = sx * (hw + .035)
        tube("Rope", (bx, -.09, H - .13), (bx, .09, H - .13), .013, "rope", 6)
        for y in (-.075, .075):
            tube("Rope", (sx * hw, y, H - .13), (bx, y * 1.2, H - .13), .012, "rope", 6)
    yf = -hd - .018
    box("Weapon_Band", (-hw + .08, -hd - .002, z0 + .10), (-.04, -hd, z0 + .13), "bone", .0)
    box("Weapon_Band", (.04, -hd - .002, z0 + .10), (hw - .08, -hd, z0 + .13), "bone", .0)
    box("Plate", (-.30, -hd - .003, H - .12), (-.12, -hd, H - .07), "bone", .001)
    for x in (-.34, .34):
        box("Staple", (x - .012, -hd - .03, H - .075), (x + .012, -hd, H - .055), "steel", .002)
    # rifle saddles inside: two notched wooden cradles
    for x in (-.32, .32):
        prism("Saddle", [(-hd + t + .01, z0 + .019), (hd - t - .01, z0 + .019), (hd - t - .01, z0 + .13),
                         (.09, z0 + .13), (.06, z0 + .08), (.0, z0 + .08), (-.03, z0 + .13), (-.06, z0 + .13),
                         (-.09, z0 + .08), (-.15, z0 + .08), (-.18, z0 + .13), (-hd + t + .01, z0 + .13)], "X",
              x - .02, x + .02, "rawwood")
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        colbox("Wall", (-hw, ya, z0), (hw, yb, H), "wood_thin")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        colbox("Wall", (xa, -hd, z0), (xb, hd, H), "wood_thin")
    colbox("Floor", (-hw, -hd, 0), (hw, hd, z0 + .015), "wood_thin")
    lt = .022
    parts = []
    for k in range(2):
        ya = -hd - .022 + k * (D + .044) / 2 + .002
        yb = -hd - .022 + (k + 1) * (D + .044) / 2 - .002
        parts.append(box("Lid_Board", (-hw - .022, ya, H), (hw + .022, yb, H + lt), "olivewood", .002))
    for x in (-hw + .06, 0, hw - .06):
        parts.append(box("Lid_Cleat", (x - .035, -hd + .005, H + lt), (x + .035, hd - .005, H + lt + .02), "olivewood",
                         .003))
    for x in (-.34, .34):
        parts.append(box("Lid_Hasp", (x - .02, -hd - .028, H - .05), (x + .02, -hd - .022, H + lt), "steel", .002))
        parts.append(box("Lid_Hinge", (x - .03, hd - .1, H + lt), (x + .03, hd + .022, H + lt + .004), "steel", .0))
    pivot = Vector((0, hd + .022, H))
    lc = colbox("Lid", (-hw - .022, -hd - .022, H), (hw + .022, hd + .022, H + lt + .02), "wood_thin")
    lid(parts, pivot, [lc], ajar=-7)
    for x in (-.34, .34):
        box("Hinge_Leaf", (x - .025, hd, H - .07), (x + .025, hd + .004, H), "steel", .0)
    BL.slot(RB.R, (0, 0, z0 + .05))


def build_weapon_case():
    """A long polymer hard case (a rifle case): a ribbed clamshell on its back hinge, cracked open, four latches, a
    carry handle and end wheels; grey foam inside with a sunken rifle-shaped recess."""
    W, D = 1.12, .36
    zb, zl = .115, .085                           # base and lid heights
    hw, hd = W / 2, D / 2
    zc = zb - .05                                 # the cavity floor
    box("Case_Base", (-hw, -hd, .012), (hw, hd, zc), "polymer", .02, col="plastic")
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - .014)))
        box("Case_Wall", (-hw, ya, zc - .01), (hw, yb, zb), "polymer", .006, col="plastic")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - .014)))
        box("Case_Wall", (xa, -hd + .014, zc - .01), (xb, hd - .014, zb), "polymer", .006, col="plastic")
    box("Base_Rim", (-hw + .006, -hd + .006, zb - .012), (hw - .006, hd - .006, zb + .004), "polymer", .004)
    for x in (-hw + .1, hw - .1):
        box("Foot", (x - .05, -hd + .03, 0), (x + .05, hd - .03, .014), "charcoal", .004)
    # ribs on the base front and back
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd + .008)))
        for z in (.045, .075):
            box("Rib", (-hw + .08, ya, z - .008), (hw - .08, yb, z + .008), "polymer", .003)
    # foam with the rifle recess
    box("Foam", (-hw + .014, -hd + .014, zc), (hw - .014, hd - .014, zc + .02), "foam", .004)
    prism("Recess", [(-.44, -.02), (-.18, -.03), (-.10, -.07), (-.04, -.07), (.0, -.03), (.42, -.025), (.42, .025),
                     (-.02, .03), (-.12, .06), (-.44, .05)], "Z", zc + .0195, zc + .021, "lining", 0)
    # front latches (bodies on the base) and the carry handle
    yf = -hd - .008
    for x in (-.40, -.13, .13, .40):
        box("Latch_Body", (x - .03, yf - .012, zb - .05), (x + .03, yf, zb - .005), "charcoal", .004)
    for x in (-.09, .09):
        box("Handle_Post", (x - .015, yf - .03, .05), (x + .015, yf, .075), "charcoal", .004)
    box("Handle", (-.11, yf - .055, .045), (.11, yf - .03, .08), "charcoal", .008)
    for sy in (-1, 1):
        cyl("Wheel", .03, .022, (0, 0, 0), "charcoal", "X", 12, .003,
            mtx=at((hw - .03, sy * (hd - .05), .03), 0, 0, 0))
    colbox("Handle", (-.11, yf - .055, .045), (.11, yf, .08), "plastic")
    # lid: ribbed top half on the back hinge, latch catches on its front
    parts = [box("Case_Lid", (-hw, -hd, zb + .004), (hw, hd, zb + .004 + zl), "polymer", .022)]
    for y in (-.09, 0, .09):
        parts.append(box("Lid_Rib", (-hw + .1, y - .018, zb + zl), (hw - .1, y + .018, zb + zl + .016), "polymer", .006))
    for x in (-.40, -.13, .13, .40):
        parts.append(box("Latch_Catch", (x - .028, yf - .01, zb + .006), (x + .028, yf + .004, zb + .035), "charcoal", .003))
    for x in (-.35, 0, .35):
        parts.append(box("Lid_Hinge", (x - .04, hd - .004, zb), (x + .04, hd + .012, zb + .03), "charcoal", .003))
    parts.append(box("Lid_Foam", (-hw + .02, -hd + .02, zb + .006), (hw - .02, hd - .02, zb + .02), "foam", .004))
    pivot = Vector((0, hd + .012, zb + .004))
    lc = colbox("Lid", (-hw, -hd, zb + .004), (hw, hd, zb + .004 + zl), "plastic")
    lid(parts, pivot, [lc], ajar=-8)
    BL.slot(RB.R, (.2, 0, zc + .03))


def build_toolbox():
    """A red steel toolbox: rolled-edge body, a lift-out grey tray inside, a lid on a back piano hinge cracked open,
    a folding handle and two front clasps."""
    W, D, H, t = .48, .22, .19, .008
    hw, hd = W / 2, D / 2
    box("Body_Floor", (-hw + t, -hd + t, 0), (hw - t, hd - t, .012), "toolred", .002)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        box("Body_Wall", (-hw, ya, 0), (hw, yb, H - .002), "toolred", .003)
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        box("Body_Wall", (xa, -hd + t, 0), (xb, hd - t, H - .002), "toolred", .003)
    box("Rim", (-hw - .004, -hd - .004, H - .012), (hw + .004, hd + .004, H), "toolred", .004)
    box("Inner_Floor", (-hw + t, -hd + t, .012), (hw - t, hd - t, .016), "lining", .0)
    # the tray on two ledges, with dividers
    for sx in (-1, 1):
        box("Tray_Ledge", (sx * (hw - t), -hd + t, H - .07), (sx * (hw - t - .006), hd - t, H - .066), "steel", .0)
    box("Tray", (-hw + t + .002, -hd + t + .002, H - .066), (hw - t - .002, hd - t - .002, H - .062), "steel", .001)
    for x in (-.09, .09):
        box("Tray_Divider", (x - .003, -hd + t + .004, H - .062), (x + .003, hd - t - .004, H - .03), "steel", .0)
    for sx in (-1, 1):
        cyl("End_Rivet", .008, .006, (0, 0, 0), "steel", "X", 8, mtx=at((sx * (hw + .001), 0, H - .05)))
    yf = -hd - .004
    for x in (-.15, .15):
        box("Clasp_Base", (x - .02, yf - .008, H - .07), (x + .02, yf, H - .03), "steel", .002)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        colbox("Wall", (-hw, ya, 0), (hw, yb, H), "sheet_metal")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        colbox("Wall", (xa, -hd, 0), (xb, hd, H), "sheet_metal")
    colbox("Floor", (-hw, -hd, 0), (hw, hd, .012), "sheet_metal")
    # lid: a shallow steel tray upside down, handle on two lugs, clasp hooks on its front
    lh = .045
    parts = [box("Lid_Top", (-hw - .006, -hd - .006, H + lh - .008), (hw + .006, hd + .006, H + lh), "toolred", .004)]
    for sy in (-1, 1):
        ya, yb = sorted((sy * (hd + .006), sy * (hd - .002)))
        parts.append(box("Lid_Skirt", (-hw - .006, ya, H), (hw + .006, yb, H + lh - .008), "toolred", .003))
    for sx in (-1, 1):
        xa, xb = sorted((sx * (hw + .006), sx * (hw - .002)))
        parts.append(box("Lid_Skirt", (xa, -hd + .002, H), (xb, hd - .002, H + lh - .008), "toolred", .003))
    for x in (-.075, .075):
        parts.append(box("Handle_Lug", (x - .012, -.015, H + lh), (x + .012, .015, H + lh + .012), "steel", .002))
    parts.append(box("Handle_Grip", (-.085, -.012, H + lh + .012), (.085, .012, H + lh + .032), "dark", .008))
    for x in (-.15, .15):
        parts.append(box("Clasp_Hook", (x - .016, yf - .01, H - .028), (x + .016, yf - .002, H + .02), "steel", .002))
    parts.append(box("Hinge", (-hw + .02, hd + .006, H - .002), (hw - .02, hd + .014, H + .008), "steel", .0))
    pivot = Vector((0, hd + .014, H))
    lc = colbox("Lid", (-hw - .006, -hd - .006, H), (hw + .006, hd + .006, H + lh), "sheet_metal")
    lid(parts, pivot, [lc], ajar=-8)
    BL.slot(RB.R, (0, 0, .03))


def build_gang_box():
    """A worksite job box: ribbed yellow steel, a lid with a deep lip on its back hinge cracked open, a padlock hasp
    with the padlock hanging open, lifting handles on the ends and graphite forklift skids."""
    W, D, H, t = 1.18, .60, .66, .012
    hw, hd = W / 2, D / 2
    sk = .07
    for y in (-hd + .1, hd - .1):
        box("Skid", (-hw, y - .05, 0), (hw, y + .05, sk), "graphite", .006, col="sheet_metal")
        box("Skid_Web", (-hw + .02, y - .03, .008), (hw - .02, y + .03, sk - .008), "lining", .0)
    z0 = sk
    box("Body_Floor", (-hw + t, -hd + t, z0), (hw - t, hd - t, z0 + .015), "yellow", .003)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        box("Body_Wall", (-hw, ya, z0), (hw, yb, H), "yellow", .006)
        ya2, yb2 = sorted((sy * (hd + .012), sy * hd))
        for z in (z0 + .12, z0 + .30, z0 + .48):
            box("Rib", (-hw + .05, ya2, z - .022), (hw - .05, yb2, z + .022), "yellow", .006)
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        box("Body_Wall", (xa, -hd + t, z0), (xb, hd - t, H), "yellow", .006)
        # lifting handle on the end
        xo = sx * (hw + .05)
        for y in (-.16, .16):
            box("Handle_Mount", (min(sx * hw, xo), y - .02, H - .2), (max(sx * hw, xo), y + .02, H - .16), "graphite", .004)
        box("Handle_Bar", (xo - .015, -.18, H - .2), (xo + .015, .18, H - .16), "graphite", .006)
    box("Inner_Floor", (-hw + t, -hd + t, z0 + .015), (hw - t, hd - t, z0 + .019), "lining", .0)
    for sx in (-1, 1):
        for sy in (-1, 1):
            xa, xb = sorted((sx * (hw + .006), sx * (hw - .05)))
            ya, yb = sorted((sy * (hd + .016), sy * (hd - .05)))
            box("Corner_Guard", (xa, ya, z0), (xb, yb, z0 + .06), "graphite", .004)
    yf = -hd - .012
    box("Hasp_Staple", (-.03, -hd - .05, H - .07), (.03, -hd, H - .05), "steel", .004)
    # a padlock hanging open from the staple
    obox("Padlock", (.05, .02, .055), at((0, yf - .04, H - .12), 0, 8, 0), "steel", .008)
    tube("Shackle", (-.016, yf - .04, H - .093), (-.016, yf - .04, H - .055), .006, "steel", 6)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        colbox("Wall", (-hw, ya, z0), (hw, yb, H), "sheet_metal")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        colbox("Wall", (xa, -hd, z0), (xb, hd, H), "sheet_metal")
    colbox("Floor", (-hw, -hd, sk), (hw, hd, z0 + .015), "sheet_metal")
    # lid: top with a raised pan and a deep lip, hasp on its front
    lh = .09
    parts = [box("Lid_Top", (-hw - .015, -hd - .015, H + lh - .014), (hw + .015, hd + .015, H + lh), "yellow", .008),
             box("Lid_Pan", (-hw + .08, -hd + .08, H + lh), (hw - .08, hd - .08, H + lh + .02), "yellow", .01)]
    for sy in (-1, 1):
        ya, yb = sorted((sy * (hd + .015), sy * (hd + .003)))
        parts.append(box("Lid_Lip", (-hw - .015, ya, H - .03), (hw + .015, yb, H + lh - .014), "yellow", .006))
    for sx in (-1, 1):
        xa, xb = sorted((sx * (hw + .015), sx * (hw + .003)))
        parts.append(box("Lid_Lip", (xa, -hd + .003, H - .03), (xb, hd - .003, H + lh - .014), "yellow", .006))
    parts.append(box("Lid_Hasp", (-.035, yf - .015, H - .06), (.035, yf - .003, H + .02), "steel", .004))
    parts.append(box("Lid_Hinge", (-hw + .05, hd + .016, H - .02), (hw - .05, hd + .03, H + .02), "graphite", .004))
    pivot = Vector((0, hd + .03, H))
    lc = colbox("Lid", (-hw - .015, -hd - .015, H), (hw + .015, hd + .015, H + lh), "sheet_metal")
    lid(parts, pivot, [lc], ajar=-7)
    BL.slot(RB.R, (0, 0, z0 + .05))


def build_metal_crate():
    """A military steel crate (high-tier gear): olive steel with two pressed bands, graphite corner caps, recessed end
    handles, two butterfly latches, a lid with a raised panel and a dark gasket, cracked open on its back hinges."""
    W, D, H, t = .84, .54, .50, .012
    hw, hd = W / 2, D / 2
    for x in (-hw + .08, hw - .08):
        box("Foot_Rail", (x - .03, -hd + .02, 0), (x + .03, hd - .02, .03), "charcoal", .004, col="sheet_metal")
    z0 = .03
    box("Body_Floor", (-hw + t, -hd + t, z0), (hw - t, hd - t, z0 + .014), "AmmoOlive", .003)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        box("Body_Wall", (-hw, ya, z0), (hw, yb, H), "AmmoOlive", .006)
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        box("Body_Wall", (xa, -hd + t, z0), (xb, hd - t, H), "AmmoOlive", .006)
    # pressed bands all round
    for z in (z0 + .11, z0 + .30):
        for sy in (-1, 1):
            ya, yb = sorted((sy * (hd + .008), sy * hd))
            box("Band", (-hw + .05, ya, z - .025), (hw - .05, yb, z + .025), "AmmoOlive", .006)
        for sx in (-1, 1):
            xa, xb = sorted((sx * (hw + .008), sx * hw))
            box("Band", (xa, -hd + .05, z - .025), (xb, hd - .05, z + .025), "AmmoOlive", .006)
    for sx in (-1, 1):
        for sy in (-1, 1):
            for z0c, z1c in ((z0 - .003, z0 + .07), (H - .07, H - .002)):
                xa, xb = sorted((sx * (hw + .012), sx * (hw - .045)))
                ya, yb = sorted((sy * (hd + .012), sy * (hd - .045)))
                box("Corner_Cap", (xa, ya, z0c), (xb, yb, z1c), "charcoal", .006)
        # recessed handle: a dark pocket plate and a bar
        xo = sx * (hw + .009)
        box("Handle_Pocket", (min(sx * hw, xo), -.11, H - .2), (max(sx * hw, xo), .11, H - .12), "lining", .004)
        box("Handle_Bar", (min(sx * hw, sx * (hw + .02)), -.08, H - .19), (max(sx * hw, sx * (hw + .02)), .08, H - .17),
            "charcoal", .004)
    box("Inner_Floor", (-hw + t, -hd + t, z0 + .014), (hw - t, hd - t, z0 + .018), "lining", .0)
    yf = -hd - .008
    for x in (-.24, .24):
        box("Latch_Base", (x - .035, -hd - .012, H - .09), (x + .035, -hd, H - .03), "charcoal", .004)
        cyl("Latch_Wing", .022, .012, (0, 0, 0), "steel", "Y", 10, .002, mtx=at((x, -hd - .017, H - .06)))
    box("Data_Plate", (-.07, -hd - .002, z0 + .17), (.07, -hd, z0 + .24), "bone", .001)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        colbox("Wall", (-hw, ya, z0), (hw, yb, H), "sheet_metal")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        colbox("Wall", (xa, -hd, z0), (xb, hd, H), "sheet_metal")
    colbox("Floor", (-hw, -hd, z0), (hw, hd, z0 + .014), "sheet_metal")
    lh = .06
    parts = [box("Lid_Shell", (-hw - .01, -hd - .01, H + .004), (hw + .01, hd + .01, H + lh), "AmmoOliveLid", .01),
             box("Lid_Panel", (-hw + .07, -hd + .07, H + lh), (hw - .07, hd - .07, H + lh + .018), "AmmoOliveLid", .008),
             box("Lid_Gasket", (-hw + .004, -hd + .004, H), (hw - .004, hd - .004, H + .004), "dark", .001)]
    for x in (-.24, .24):
        parts.append(box("Latch_Keeper", (x - .03, yf - .012, H - .02), (x + .03, yf - .002, H + .03), "charcoal", .003))
    for x in (-.25, .25):
        parts.append(box("Lid_Hinge", (x - .05, hd + .01, H - .02), (x + .05, hd + .025, H + .03), "charcoal", .004))
    pivot = Vector((0, hd + .025, H))
    lc = colbox("Lid", (-hw - .01, -hd - .01, H), (hw + .01, hd + .01, H + lh), "sheet_metal")
    lid(parts, pivot, [lc], ajar=-7)
    BL.slot(RB.R, (0, 0, z0 + .05))


def carcass(W, D, H, mat, plinth, top_mat="bench_top", top_t=.035, t=.018):
    """A cabinet carcass: sides, back, base on a recessed plinth, a top overhanging the front."""
    hw, hd = W / 2, D / 2
    box("Plinth", (-hw + .04, -hd + .05, 0), (hw - .04, hd - .02, plinth), "dark", .004)
    box("Side", (-hw, -hd, plinth), (-hw + t, hd, H - top_t), mat, .004)
    box("Side", (hw - t, -hd, plinth), (hw, hd, H - top_t), mat, .004)
    box("Back", (-hw + t, hd - t, plinth), (hw - t, hd, H - top_t), mat, .003)
    box("Base", (-hw + t, -hd, plinth), (hw - t, hd - t, plinth + t), "lining", .003)
    box("Top", (-hw - .01, -hd - .02, H - top_t), (hw + .01, hd + .005, H), top_mat, .005)
    colbox("Side", (-hw, -hd, 0), (-hw + t, hd, H), "sheet_metal")
    colbox("Side", (hw - t, -hd, 0), (hw, hd, H), "sheet_metal")
    colbox("Back", (-hw + t, hd - t, 0), (hw - t, hd, H), "sheet_metal")
    colbox("Base", (-hw + t, -hd, 0), (hw - t, hd - t, plinth + t), "sheet_metal")
    colbox("Top", (-hw - .01, -hd - .02, H - top_t), (hw + .01, hd + .005, H), "wood_thick")


def drawer_stack(W, D, heights, z_top, mat, ajars, pull_mat="steel", slot0=0, t=.018, front_t=.02, label=True):
    """Drawers hung on the carcass sides under z_top (top first), each an OPEN_DRAWER_n with a LOOT_SLOT_n."""
    hw, hd = W / 2, D / 2
    iw = W - 2 * t - .002
    depth = D - t - .03
    yb = -hd - .001
    yc = yb + depth / 2
    gap = .004
    z = z_top
    out = []
    for n, zh in enumerate(heights):
        z1 = z
        z0 = z1 - zh
        z = z0 - gap
        parts = [box("Drawer_Front", (-hw + .004, yb - front_t, z0), (hw - .004, yb, z1), mat, .004)]
        hz = max(.04, zh * .7)
        parts.append(box("Drawer_Bottom", (-iw / 2 + .015, yb, z0 + .012), (iw / 2 - .015, yb + depth, z0 + .022),
                         "lining", .0))
        for sx in (-1, 1):
            xa, xb = sorted((sx * iw / 2, sx * (iw / 2 - .012)))
            parts.append(box("Drawer_Side", (xa, yb, z0 + .012), (xb, yb + depth, z0 + .012 + hz), mat, .0))
        parts.append(box("Drawer_Back", (-iw / 2 + .012, yb + depth - .012, z0 + .012), (iw / 2 - .012, yb + depth,
                                                                                         z0 + .012 + hz), mat, .0))
        # a full-width pull in an aluminium channel under the drawer's top edge
        parts.append(box("Pull_Channel", (-hw + .03, yb - front_t - .016, z1 - .022), (hw - .03, yb - front_t, z1 - .004),
                         pull_mat, .003))
        if label and zh > .07:
            parts.append(box("Label", (-.04, yb - front_t - .002, z1 - .05), (.04, yb - front_t, z1 - .03), "bone", .0))
        cols = [colbox("Drawer_Front", (-hw + .004, yb - front_t - .016, z0), (hw - .004, yb, z1), "sheet_metal"),
                colbox("Drawer_Bottom", (-iw / 2 + .015, yb, z0 + .012), (iw / 2 - .015, yb + depth, z0 + .022),
                       "sheet_metal")]
        out.append(drawer(parts, n, ajars[n % len(ajars)], depth * .8, cols, (0, yc, z0 + .05), slot0 + n))
    return out


def build_garage_cabinet():
    """A charcoal steel workshop drawer cabinet (placed in the garages; same 1.4 x 0.6 x 0.92 footprint): a butcher-
    block top, three wide drawers on runners with aluminium pull channels and blank label clips, a recessed plinth,
    a side tool rail with a hanging rag."""
    addmat("bench_top", "BenchTop", "wood_thick", "wood_boards_stained", (1, .95, .9))
    W, D, H, P = 1.40, .60, .92, .09
    carcass(W, D, H, "charcoal", P)
    avail = H - .035 - P - .03
    hs = [avail * .28, avail * .32, avail * .40]
    hs = [h - .004 for h in hs]
    drawer_stack(W, D, hs, H - .035 - .012, "charcoal", [.04, .03, .05])
    # side rail with a rag
    hw = W / 2
    for y in (-.2, .2):
        box("Rail_Post", (hw, y - .01, .70), (hw + .04, y + .01, .72), "steel", .002)
    tube("Rail", (hw + .04, -.22, .71), (hw + .04, .22, .71), .008, "steel", 8)
    obox("Rag", (.012, .18, .22), at((hw + .046, .05, .605)), "cloth_sand", .006)


def build_tool_chest():
    """A rolling mechanic's tool chest (new): red steel on four casters, a top till under a lid on a back hinge (cracked
    open, OPEN_LID_0 + LOOT_SLOT_4), four graduated drawers (OPEN_DRAWER_0-3, LOOT_SLOT_0-3) with steel pull channels,
    a side push handle and a rubber bumper."""
    W, D = .68, .46
    cz = .11                                       # casters
    H = .98
    hw, hd = W / 2, D / 2
    t = .016
    # casters
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * (hw - .06), sy * (hd - .06)
            box("Caster_Plate", (x - .04, y - .04, cz - .012), (x + .04, y + .04, cz), "steel", .002)
            box("Caster_Fork", (x - .025, y - .012, .05), (x + .025, y + .012, cz - .012), "steel", .003)
            cyl("Caster_Wheel", .05, .03, (0, 0, 0), "dark", "X", 14, .004, mtx=at((x, y, .05)))
    box("Bottom", (-hw, -hd, cz), (hw, hd, cz + .02), "toolred", .004)
    box("Side", (-hw, -hd, cz + .02), (-hw + t, hd, H - .12), "toolred", .004)
    box("Side", (hw - t, -hd, cz + .02), (hw, hd, H - .12), "toolred", .004)
    box("Back", (-hw + t, hd - t, cz + .02), (hw - t, hd, H - .12), "toolred", .003)
    # the till: walls up to the lid seam, a liner floor
    tz0, tz1 = H - .12, H - .045
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        box("Till_Wall", (-hw, ya, tz0), (hw, yb, tz1), "toolred", .004)
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        box("Till_Wall", (xa, -hd + t, tz0), (xb, hd - t, tz1), "toolred", .004)
    box("Till_Floor", (-hw + t, -hd + t, tz0), (hw - t, hd - t, tz0 + .012), "lining", .0)
    box("Bumper", (-hw - .006, -hd - .014, cz - .006), (hw + .006, -hd + .01, cz + .02), "dark", .006)
    # push handle on the right side (+X)
    for y in (-.15, .15):
        box("Handle_Mount", (hw, y - .015, H - .2), (hw + .05, y + .015, H - .17), "steel", .003)
    tube("Push_Handle", (hw + .05, -.17, H - .185), (hw + .05, .17, H - .185), .014, "steel", 10)
    colbox("Body", (-hw, -hd + .03, cz), (hw, hd, tz0 + .012), "sheet_metal")
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        colbox("Till_Wall", (-hw, ya, tz0), (hw, yb, tz1), "sheet_metal")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        colbox("Till_Wall", (xa, -hd, tz0), (xb, hd, tz1), "sheet_metal")
    # drawers: front at y = -hd, the carcass front is open between the sides
    top = tz0 - .006
    heights = [.075, .095, .13, .19]
    k = (top - (cz + .02) - .004 * len(heights)) / sum(heights)
    heights = [h * k for h in heights]
    drawer_stack(W, D, heights, top, "toolred", [.035, .045, .03, .04], t=t, label=False)
    # the till lid
    lh = .045
    parts = [box("Lid_Top", (-hw - .006, -hd - .006, tz1 + lh - .01), (hw + .006, hd + .006, tz1 + lh), "toolred", .006)]
    for sy in (-1, 1):
        ya, yb = sorted((sy * (hd + .006), sy * (hd - .002)))
        parts.append(box("Lid_Skirt", (-hw - .006, ya, tz1), (hw + .006, yb, tz1 + lh - .01), "toolred", .003))
    for sx in (-1, 1):
        xa, xb = sorted((sx * (hw + .006), sx * (hw - .002)))
        parts.append(box("Lid_Skirt", (xa, -hd + .002, tz1), (xb, hd - .002, tz1 + lh - .01), "toolred", .003))
    parts.append(box("Lid_Pull", (-.12, -hd - .022, tz1 + .008), (.12, -hd - .006, tz1 + .022), "steel", .004))
    parts.append(box("Lid_Hinge", (-hw + .03, hd - .002, tz1 - .006), (hw - .03, hd + .008, tz1 + .006), "steel", .0))
    pivot = Vector((0, hd + .008, tz1))
    lc = colbox("Lid", (-hw - .006, -hd - .006, tz1), (hw + .006, hd + .006, tz1 + lh), "sheet_metal")
    lid(parts, pivot, [lc], ajar=-8)
    BL.slot(RB.R, (0, 0, tz0 + .04), 4)


# ============================================================================================== shared geometry
def sweep(name, pts, r, mat, segs=8, closed=False, caps=True, parent=None):
    """A round tube along a polyline (parallel-transport frames). One mesh; caps on open ends."""
    pts = [Vector(p) for p in pts]
    n = len(pts)
    tangents = []
    for i in range(n):
        if closed:
            t = pts[(i + 1) % n] - pts[i - 1]
        else:
            t = pts[min(i + 1, n - 1)] - pts[max(i - 1, 0)]
        tangents.append(t.normalized())
    ref = Vector((0, 0, 1)) if abs(tangents[0].z) < .9 else Vector((1, 0, 0))
    u = tangents[0].cross(ref).normalized()
    verts, rings = [], []
    for i in range(n):
        if i:
            # transport u onto the new tangent
            u = (u - tangents[i] * u.dot(tangents[i])).normalized()
        v = tangents[i].cross(u)
        ring = []
        for k in range(segs):
            a = 2 * math.pi * k / segs
            ring.append(len(verts))
            verts.append(tuple(pts[i] + (u * math.cos(a) + v * math.sin(a)) * r))
        rings.append(ring)
    faces = []
    for i in range(n if closed else n - 1):
        a, b = rings[i], rings[(i + 1) % n]
        for k in range(segs):
            q = (k + 1) % segs
            faces.append((a[k], a[q], b[q], b[k]))
    if caps and not closed:
        faces.append(tuple(reversed(rings[0])))
        faces.append(tuple(rings[-1]))
    ob = C.mesh(name, verts, faces, BL.M[mat], None)
    ob.parent = parent or RB.R
    finish_mesh(ob, 0, smooth=60)
    return ob


def struts(name, edges, r, mat, segs=6):
    """Many straight tubes (a list of (a, b) point pairs) as one mesh, open-ended (their ends meet at joints)."""
    verts, faces = [], []
    for a, b in edges:
        a, b = Vector(a), Vector(b)
        t = (b - a).normalized()
        u = t.cross(Vector((0, 0, 1)) if abs(t.z) < .9 else Vector((1, 0, 0))).normalized()
        v = t.cross(u)
        base = len(verts)
        for p in (a, b):
            for k in range(segs):
                ang = 2 * math.pi * k / segs
                verts.append(tuple(p + (u * math.cos(ang) + v * math.sin(ang)) * r))
        for k in range(segs):
            q = (k + 1) % segs
            faces.append((base + k, base + q, base + segs + q, base + segs + k))
    ob = C.mesh(name, verts, faces, BL.M[mat], None)
    ob.parent = RB.R
    finish_mesh(ob, 0, smooth=60)
    return ob


def beam_col(name, a, b, w, phys):
    """A square convex collision beam of width w from a to b."""
    a, b = Vector(a), Vector(b)
    q = (b - a).to_track_quat("Z", "Y")
    m = Matrix.Translation((a + b) / 2) @ q.to_matrix().to_4x4()
    co = C.col_mesh(name, box_corners((w, w, (b - a).length), m), BOX_FACES, phys)
    co.parent = RB.R
    return co


def chain(name, a, b, links=None):
    """A chain as a thin steel tube with a few link bumps (stylized)."""
    return sweep(name, [a, b], .006, "steel", 6)


def play_mats():
    addmat("pg_sage", "PlaySageSteel", "sheet_metal", "truck_paint_white", (.36, .48, .36), rough=.55)
    addmat("pg_cream", "PlayCreamSteel", "sheet_metal", "truck_paint_white", (.78, .74, .64), rough=.55)
    addmat("pg_clay", "PlayClayPlastic", "plastic", "truck_paint_white", (.72, .33, .19), rough=.5)
    addmat("pg_ochre", "PlayOchrePlastic", "plastic", "truck_paint_white", (.80, .60, .25), rough=.5)
    addmat("pg_teal", "PlayTealPlastic", "plastic", "truck_paint_white", (.30, .52, .50), rough=.5)
    addmat("rubber", "Rubber", "plastic", None, (.035, .035, .038), rough=.85)
    addmat("sand", "Sand", "sand", "construction_sand")
    addmat("footing", "FootingConcrete", "concrete", "concrete_smooth", (.85, .83, .78))


def footing(x, y, s=.24, h=.05):
    box("Footing", (x - s / 2, y - s / 2, 0), (x + s / 2, y + s / 2, h), "footing", .01)


# ============================================================================================== playground
def swing_frame(x0, x1, top, spread, mat="pg_sage", r=.045, y=0.0):
    """An A-frame swing beam from x0 to x1 at height `top` on the line Y = y, legs splayed +-spread, footings."""
    sweep("Beam", [(x0 - .08, y, top), (x1 + .08, y, top)], r * 1.1, mat, 10)
    for x in (x0, x1):
        for sy in (-1, 1):
            a, b = (x, y + sy * spread, 0.03), (x, y, top)
            sweep("Leg", [a, b], r, mat, 10)
            footing(x, y + sy * spread)
            beam_col("Leg", a, b, r * 2, "sheet_metal")
        zb = top * .45
        reach = spread * (1 - (zb - .03) / (top - .03))
        sweep("Brace", [(x, y - reach, zb), (x, y + reach, zb)], r * .7, mat, 8)
    beam_col("Beam", (x0 - .08, y, top), (x1 + .08, y, top), r * 2.2, "sheet_metal")


def belt_seat(x, top, z_seat, mat="rubber", one_chain=False, y=0.0):
    """A belt seat on two chains (or hanging by one chain: the other snapped, the seat tipped down)."""
    w = .44
    for sx in (-1, 1):
        sweep("Hanger", [(x + sx * .2, y, top + .03), (x + sx * .2, y, top - .08)], .012, "steel", 6)
    if not one_chain:
        for sx in (-1, 1):
            chain("Chain", (x + sx * .2, y, top - .08), (x + sx * .2, y, z_seat + .03))
        obox("Seat", (w, .16, .03), at((x, y, z_seat)), mat, .01, "plastic")
        for sx in (-1, 1):
            obox("Seat_Clamp", (.03, .05, .05), at((x + sx * .2, y, z_seat + .02)), "steel", .005)
    else:
        ax = x + .2
        chain("Chain", (ax, y, top - .08), (ax, y, z_seat + .25))
        m = Matrix.Translation((ax, y, z_seat + .25)) @ Matrix.Rotation(math.radians(-78), 4, "Y") @ \
            Matrix.Translation((-w / 2, 0, 0))
        obox("Seat", (w, .16, .03), m, mat, .01, "plastic")
        obox("Seat_Clamp", (.03, .05, .05), at((ax, y, z_seat + .25)), "steel", .005)
        sweep("Loose_Chain", [(x - .2, y, top - .08), (x - .2, y + .02, top - .5), (x - .17, y + .05, top - .9)], .006,
              "steel", 6)


def build_playground_set():
    """Rebuilt (same 8 x 6 m pitch): a two-bay A-frame swing with a belt seat, a toddler cradle and a seat hanging by
    one snapped chain, and a slide tower with a ladder, rails and a long slide; faded sage steel, clay plastic, leaf
    litter."""
    play_mats()
    top = 2.35
    yS = 1.4                                       # swing beam line
    swing_frame(-3.6, .2, top, .95, y=yS)
    belt_seat(-2.65, top, .45, y=yS)
    belt_seat(-1.75, top, .45, one_chain=True, y=yS)
    # toddler cradle seat
    x = -.65
    for sx in (-1, 1):
        sweep("Hanger", [(x + sx * .2, yS, top + .03), (x + sx * .2, yS, top - .08)], .012, "steel", 6)
        chain("Chain", (x + sx * .2, yS, top - .08), (x + sx * .2, yS, .70))
    box("Cradle_Seat", (x - .22, yS - .16, .52), (x + .22, yS + .16, .6), "pg_clay", .03)
    for sy in (-1, 1):
        box("Cradle_Side", (x - .22, yS + sy * .14 - .02, .57), (x + .22, yS + sy * .14 + .02, .74), "pg_clay", .02)
    for sx in (-1, 1):
        box("Cradle_End", (x + sx * .2 - .02, yS - .16, .57), (x + sx * .2 + .02, yS + .16, .74), "pg_clay", .02)
    colbox("Cradle", (x - .24, yS - .18, .52), (x + .24, yS + .18, .74), "plastic")
    # slide tower at x +2.3, platform at 1.4
    tx, ty, pz = 2.3, .8, 1.4
    s = .55
    for sx in (-1, 1):
        for sy in (-1, 1):
            px, py = tx + sx * s, ty + sy * s
            box("Tower_Post", (px - .05, py - .05, 0), (px + .05, py + .05, 2.33), "post", .008, col="wood_thick")
            footing(px, py, .2, .04)
    box("Platform", (tx - s - .04, ty - s - .04, pz - .06), (tx + s + .04, ty + s + .04, pz), "wood", .006,
        col="wood_thick")
    for k in range(6):
        y = ty - s + k * (2 * s) / 5
        box("Deck_Board", (tx - s - .05, y - .07, pz), (tx + s + .05, y + .07, pz + .012), "wood", .002)
    # rails on the back (+Y) and the +X side; panels in clay
    for z in (pz + .45, pz + .85):
        box("Rail", (tx - s, ty + s - .025, z - .025), (tx + s, ty + s + .025, z + .025), "pg_sage", .008)
        box("Rail", (tx + s - .025, ty - s, z - .025), (tx + s + .025, ty + s, z + .025), "pg_sage", .008)
    box("Panel", (tx - s + .05, ty + s - .015, pz + .1), (tx + s - .05, ty + s + .015, pz + .42), "pg_clay", .015,
        col="plastic")
    colbox("Rail", (tx + s - .03, ty - s, pz), (tx + s + .03, ty + s, pz + .88), "sheet_metal")
    # roof
    for sx in (-1, 1):
        top_pts = [(tx, ty - s - .2, 2.6), (tx + sx * (s + .2), ty - s - .2, 2.25), (tx + sx * (s + .2), ty + s + .2, 2.25),
                   (tx, ty + s + .2, 2.6)]
        verts = top_pts + [(px, py, pz2 - .04) for px, py, pz2 in top_pts]
        BL.prism_mesh("Roof", verts, "pg_clay", RB.R)
        co = C.col_mesh("Roof", verts, [(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)],
                        "plastic")
        co.parent = RB.R
    # ladder on -X
    lx = tx - s - .05
    for sy in (-1, 1):
        a, b = (lx - .75, ty + sy * .22, .03), (lx, ty + sy * .22, pz)
        sweep("Ladder_Rail", [a, b], .028, "pg_sage", 8)
        beam_col("Ladder_Rail", a, b, .05, "sheet_metal")
    for k in range(1, 5):
        f = k / 5
        p = Vector((lx - .75, 0, 0)).lerp(Vector((lx, 0, pz)), f)
        box("Ladder_Step", (p.x - .05, ty - .22, p.z - .015), (p.x + .05, ty + .22, p.z + .015), "wood", .004)
    # slide down toward -Y from the front edge
    ang = math.radians(32)
    L = (pz - .3) / math.sin(ang)
    m = Matrix.Translation((tx, ty - s - .04, pz)) @ Matrix.Rotation(ang, 4, "X") @ Matrix.Translation((0, -L / 2, -.02))
    obox("Slide_Chute", (.5, L, .03), m, "pg_ochre", .01, "plastic")
    for sx in (-1, 1):
        obox("Slide_Wall", (.03, L, .16), m @ Matrix.Translation((sx * .265, 0, .065)), "pg_ochre", .012)
    run = L * math.cos(ang)
    ey = ty - s - .04 - run
    obox("Slide_Run_Out", (.5, .5, .03), at((tx, ey - .23, .3 - .02)), "pg_ochre", .01, "plastic")
    for sx in (-1, 1):
        box("Slide_Leg", (tx + sx * .2 - .025, ey - .45, 0), (tx + sx * .2 + .025, ey - .4, .28), "pg_sage", .006)
    leaves(30, (-3.4, -1.6, 3.2, 2.2), 31)


def build_see_saw():
    """A see-saw: a 3.6 m beam on a steel fulcrum, tipped down at one end onto a half-buried tyre, clay saddles with
    hand grips; the paint faded and leaves around."""
    play_mats()
    hz = .58
    tilt = math.radians(9)
    # fulcrum: two splayed steel legs each side and a pivot tube
    for sy in (-1, 1):
        for sx in (-1, 1):
            a, b = (sx * .35, sy * .22, .02), (0, sy * .12, hz - .02)
            sweep("Fulcrum_Leg", [a, b], .035, "pg_sage", 8)
            beam_col("Fulcrum", a, b, .06, "sheet_metal")
    box("Fulcrum_Base", (-.45, -.3, 0), (.45, .3, .03), "footing", .01, col="concrete")
    cyl("Pivot_Tube", .05, .32, (0, 0, hz), "steel", "Y", 12, .004)
    m = Matrix.Translation((0, 0, hz + .06)) @ Matrix.Rotation(tilt, 4, "Y")
    obox("Beam", (3.6, .14, .1), m, "pg_sage", .02, "sheet_metal")
    for sx in (-1, 1):
        sm = m @ Matrix.Translation((sx * 1.55, 0, .084))
        obox("Saddle", (.36, .26, .07), sm, "pg_clay", .03, "plastic")
        hm = m @ Matrix.Translation((sx * 1.25, 0, .05))
        for sy in (-1, 1):
            sweep("Grip", [tuple(hm @ Vector((0, sy * .055, 0))), tuple(hm @ Vector((0, sy * .11, .24))),
                           tuple(hm @ Vector((0, 0, .32)))], .016, "steel", 6)
        beam_col("Grip", tuple(hm @ Vector((0, 0, 0))), tuple(hm @ Vector((0, 0, .32))), .05, "sheet_metal")
    # tyres half sunk under each end
    for sx in (-1, 1):
        sweep("Tyre", [(sx * 1.55 + .26 * math.cos(2 * math.pi * k / 16), .26 * math.sin(2 * math.pi * k / 16), .06)
                       for k in range(16)], .06, "rubber", 8, closed=True)
        colbox("Tyre", (sx * 1.55 - .32, -.32, 0), (sx * 1.55 + .32, .32, .12), "plastic")
    leaves(16, (-1.7, -.45, 1.7, .45), 7)


def build_roundabout():
    """A roundabout: a 2 m steel deck on a central bearing, four radial grab rails meeting at a hub post, a worn
    rim, tilted a little on its bearing; leaves on the deck."""
    play_mats()
    tilt = Matrix.Rotation(math.radians(2.5), 4, "X")
    base = Matrix.Translation((0, 0, .32)) @ tilt
    lathe("Bearing", [(0, 0), (.32, 0), (.32, .04), (.12, .08), (.10, .28), (0, .28)], "footing", 16)
    deck_prof = [(0, -.05), (1.0, -.05), (1.02, -.02), (1.02, .02), (1.0, .04), (0, .04)]
    ob = lathe("Deck", deck_prof, "pg_ochre", 32)
    ob.data.transform(base)
    ob = lathe("Deck_Plate", [(0, .04), (.9, .04), (.9, .046), (0, .046)], "steel", 24)
    ob.data.transform(base)
    ob = lathe("Hub", [(0, .04), (.07, .04), (.07, .78), (.09, .80), (0, .83)], "pg_sage", 12)
    ob.data.transform(base)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        d = Vector((math.cos(a), math.sin(a), 0))
        pts = [d * .07 + Vector((0, 0, .70)), d * .55 + Vector((0, 0, .70)), d * .85 + Vector((0, 0, .52)),
               d * .88 + Vector((0, 0, .046))]
        sweep("Grab_Rail", [tuple(base @ p) for p in pts], .022, "pg_sage", 8)
    # collision: the deck as a 16-sided slab, tilted with it, and the hub
    pts = [(1.0 * math.cos(2 * math.pi * k / 16), 1.0 * math.sin(2 * math.pi * k / 16)) for k in range(16)]
    vs = [tuple(base @ Vector((x, y, z))) for z in (-.05, .046) for x, y in pts]
    fs = [tuple(reversed(range(16))), tuple(range(16, 32))] + [(k, (k + 1) % 16, 16 + (k + 1) % 16, 16 + k)
                                                              for k in range(16)]
    co = C.col_mesh("Deck", vs, fs, "sheet_metal")
    co.parent = RB.R
    colbox("Bearing", (-.3, -.3, 0), (.3, .3, .28), "concrete")
    beam_col("Hub", tuple(base @ Vector((0, 0, .04))), tuple(base @ Vector((0, 0, .8))), .12, "sheet_metal")
    leaves(16, (-1.3, -1.3, 1.3, 1.3), 11, avoid=(-1.05, -1.05, 1.05, 1.05))


def rider_base():
    """The spring rider's concrete plate and coil spring (a helix), up to Z .42."""
    box("Base_Plate", (-.28, -.28, 0), (.28, .28, .04), "footing", .01, col="concrete")
    pts = []
    for k in range(6 * 16 + 1):
        a = 2 * math.pi * k / 16
        pts.append((.11 * math.cos(a), .11 * math.sin(a), .07 + .33 * k / (6 * 16)))
    sweep("Spring", pts, .022, "steel", 8)
    for z in (.04, .40):
        cyl("Spring_Plate", .15, .03, (0, 0, z + .015), "steel", "Z", 16, .004)
    colbox("Spring", (-.14, -.14, .04), (.14, .14, .43), "sheet_metal")


def build_spring_rider():
    """A spring rider pony: a chunky stylized clay pony body with a saddle, a sage mane, steel grips through its head and
    foot pegs, on a coil spring; one ear snapped off."""
    play_mats()
    rider_base()
    z = .43
    obox("Body", (.26, .62, .30), at((0, 0, z + .15)), "pg_clay", .09, "plastic")
    obox("Neck", (.18, .2, .34), at((0, -.27, z + .38), 0, -28), "pg_clay", .07, "plastic")
    obox("Head", (.17, .32, .17), at((0, -.42, z + .55), 0, 12), "pg_clay", .06, "plastic")
    obox("Snout", (.14, .12, .12), at((0, -.56, z + .51), 0, 12), "pg_cream", .04)
    obox("Ear", (.05, .03, .1), at((-.05, -.36, z + .66), 0, -10), "pg_clay", .015)
    obox("Ear_Stub", (.05, .03, .03), at((.05, -.36, z + .63)), "pg_clay", .01)
    obox("Mane", (.05, .28, .14), at((0, -.25, z + .46), 0, -35), "pg_sage", .02)
    obox("Saddle", (.30, .26, .05), at((0, .04, z + .33)), "pg_ochre", .02)
    obox("Tail", (.06, .18, .06), at((0, .36, z + .25), 0, 35), "pg_sage", .02)
    sweep("Grip", [(-.15, -.42, z + .58), (.15, -.42, z + .58)], .018, "steel", 8)
    sweep("Pegs", [(-.2, -.12, z + .07), (.2, -.12, z + .07)], .016, "steel", 8)
    colbox("Rider_Body", (-.13, -.31, z), (.13, .31, z + .30), "plastic")
    leaves(10, (-.45, -.5, .45, .5), 5, avoid=(-.3, -.3, .3, .3))


def build_spring_rider_car():
    """A spring rider car: a stubby ochre car with a teal bonnet stripe, a seat in its open cockpit, a steering wheel,
    painted wheels, on a coil spring; a headlight cracked out."""
    play_mats()
    rider_base()
    z = .43
    obox("Car_Body", (.36, .72, .22), at((0, 0, z + .11)), "pg_ochre", .08, "plastic")
    obox("Bonnet", (.30, .26, .10), at((0, -.22, z + .26)), "pg_ochre", .05)
    obox("Stripe", (.08, .26, .012), at((0, -.22, z + .312)), "pg_teal", .004)
    obox("Seat_Back", (.28, .06, .22), at((0, .22, z + .33)), "pg_teal", .025)
    obox("Seat", (.26, .18, .05), at((0, .13, z + .245)), "pg_teal", .02)
    ring = [(.11 * math.cos(2 * math.pi * k / 14), -.08, z + .40 + .11 * math.sin(2 * math.pi * k / 14)) for k in
            range(14)]
    sweep("Steering_Wheel", [(x, y + .02 * 0, zz) for x, y, zz in ring], .014, "rubber", 6, closed=True)
    sweep("Steering_Column", [(0, -.08, z + .40), (0, -.16, z + .26)], .016, "steel", 6)
    for sx in (-1, 1):
        for sy in (-1, 1):
            cyl("Wheel", .1, .05, (0, 0, 0), "rubber", "X", 14, .01, mtx=at((sx * .19, sy * .24, z + .06)))
    cyl("Headlight", .035, .02, (0, 0, 0), "pg_cream", "Y", 10, .004, mtx=at((-.1, -.36, z + .14)))
    colbox("Rider_Body", (-.18, -.36, z), (.18, .36, z + .31), "plastic")
    colbox("Rider_Seat", (-.15, -.2, z + .31), (.15, .25, z + .5), "plastic")
    leaves(10, (-.45, -.5, .45, .5), 6, avoid=(-.3, -.3, .3, .3))


def build_climbing_dome():
    """A climbing dome: a 2.8 m geodesic half-sphere of sage steel bars on a ground ring with ochre hand grips;
    every bar has its own convex collision."""
    play_mats()
    R = 1.4
    bm = bmesh.new()
    bmesh.ops.create_icosphere(bm, subdivisions=2, radius=R)
    # sit the equator on the ground: keep edges whose ends are at or above the equator
    edges = []
    for e in bm.edges:
        a, b = e.verts[0].co.copy(), e.verts[1].co.copy()
        if a.z >= -1e-4 and b.z >= -1e-4:
            edges.append((a, b))
    bm.free()
    zmin = min(min(a.z, b.z) for a, b in edges)
    edges = [(a + Vector((0, 0, .03 - zmin)), b + Vector((0, 0, .03 - zmin))) for a, b in edges]
    struts("Dome_Bars", [(tuple(a), tuple(b)) for a, b in edges], .028, "pg_sage", 6)
    for k, (a, b) in enumerate(edges):
        beam_col("Bar", a, b, .045, "sheet_metal")
    # ground ring and grips
    ring = [(R * math.cos(2 * math.pi * k / 20), R * math.sin(2 * math.pi * k / 20), .03) for k in range(20)]
    sweep("Ground_Ring", ring, .035, "pg_sage", 8, closed=True)
    rng = random.Random(8)
    joints = sorted({(round(p.x, 3), round(p.y, 3), round(p.z, 3)) for a, b in edges for p in (a, b) if p.z > .3})
    for j in rng.sample(joints, min(9, len(joints))):
        cyl("Grip", .045, .05, j, "pg_ochre", "Z", 10, .01)
    leaves(20, (-1.2, -1.2, 1.2, 1.2), 13)


def build_monkey_bars():
    """Monkey bars: two ladder ends and a 3 m horizontal ladder at 2.05 m, sage steel with steel rungs; one rung gone."""
    play_mats()
    hx, hy, H = 1.5, .3, 2.05
    for sx in (-1, 1):
        for sy in (-1, 1):
            a, b = (sx * hx, sy * hy, 0.04), (sx * hx, sy * hy, H)
            sweep("Upright", [a, b], .04, "pg_sage", 10)
            beam_col("Upright", a, b, .07, "sheet_metal")
            footing(sx * hx, sy * hy, .2, .04)
        for k in range(1, 5):
            z = .35 * k
            sweep("End_Rung", [(sx * hx, -hy, z), (sx * hx, hy, z)], .018, "steel", 8)
            beam_col("End_Rung", (sx * hx, -hy, z), (sx * hx, hy, z), .036, "sheet_metal")
    for sy in (-1, 1):
        a, b = (-hx - .05, sy * hy, H), (hx + .05, sy * hy, H)
        sweep("Side_Rail", [a, b], .04, "pg_sage", 10)
        beam_col("Side_Rail", a, b, .07, "sheet_metal")
    for k in range(10):
        if k == 6:
            continue
        x = -hx + .15 + k * (2 * hx - .3) / 9
        sweep("Rung", [(x, -hy, H), (x, hy, H)], .018, "steel", 8)
        beam_col("Rung", (x, -hy, H), (x, hy, H), .036, "sheet_metal")
    # the missing rung lies in the grass
    sweep("Fallen_Rung", [(.6, -.5, .02), (.9, -.2, .02)], .018, "steel", 8)
    leaves(14, (-1.5, -.5, 1.5, .5), 17)


def build_basket_swing():
    """A basket (nest) swing: a sage A-frame with a 1 m rope-net basket hanging on four ropes; one rope has slipped so
    the basket hangs tilted."""
    play_mats()
    top = 2.3
    swing_frame(-1.2, 1.2, top, 1.0)
    cx, cz = 0, .55
    tilt = Matrix.Translation((cx, 0, cz)) @ Matrix.Rotation(math.radians(8), 4, "X")
    ring = [tuple(tilt @ Vector((.5 * math.cos(2 * math.pi * k / 20), .5 * math.sin(2 * math.pi * k / 20), 0)))
            for k in range(20)]
    sweep("Basket_Ring", ring, .035, "rubber", 8, closed=True)
    ob = cyl("Basket_Net", .48, .012, (0, 0, 0), "rope", "Z", 20, .0, mtx=tilt @ Matrix.Translation((0, 0, -.03)))
    for k in range(6):
        a = math.pi * k / 6
        p = tilt @ Vector((.48 * math.cos(a), .48 * math.sin(a), -.03))
        q = tilt @ Vector((-.48 * math.cos(a), -.48 * math.sin(a), -.03))
        sweep("Net_Cord", [tuple(p), tuple(q)], .008, "rope", 5)
    for k, (dx, dy) in enumerate(((-.35, -.35), (.35, -.35), (-.35, .35), (.35, .35))):
        p = tilt @ Vector((dx * 1.02, dy * 1.02, 0))
        q = Vector((dx * .9, 0, top - .05))
        sweep("Rope", [tuple(p), tuple(q)], .012, "rope", 6)
    oc = [(.5 * math.cos(2 * math.pi * (k + .5) / 8), .5 * math.sin(2 * math.pi * (k + .5) / 8)) for k in range(8)]
    vs = [tuple(tilt @ Vector((x, y, z))) for z in (-.06, .04) for x, y in oc]
    fs = [tuple(reversed(range(8))), tuple(range(8, 16))] + [(k, (k + 1) % 8, 8 + (k + 1) % 8, 8 + k) for k in range(8)]
    co = C.col_mesh("Basket", vs, fs, "fabric")
    co.parent = RB.R
    for k, (dx, dy) in enumerate(((-.35, -.35), (.35, -.35), (-.35, .35), (.35, .35))):
        beam_col("Rope", tuple(tilt @ Vector((dx * 1.02, dy * 1.02, 0))), (dx * .9, 0, top - .05), .02, "fabric")
    leaves(14, (-1.1, -.9, 1.1, .9), 19)


def build_sandpit():
    """A sandpit: a 2.4 m square of stacked timber sleepers with corner seats, a sand fill with a mound, a forgotten
    ochre bucket on its side and a spade, leaves blown in."""
    play_mats()
    addmat("sleeper", "Sleeper", "wood_thick", "wood_boards_stained", (.62, .55, .48))
    S, t, h = 1.2, .14, .12
    for layer in range(2):
        z0, z1 = layer * h, (layer + 1) * h - .004
        for sx in (-1, 1):
            xa, xb = sorted((sx * S, sx * (S - t)))
            yr = (-S, S) if layer == 0 else (-S + t, S - t)
            box("Sleeper", (xa, yr[0], z0), (xb, yr[1], z1), "sleeper", .01)
        for sy in (-1, 1):
            ya, yb = sorted((sy * S, sy * (S - t)))
            xr = (-S + t, S - t) if layer == 0 else (-S, S)
            box("Sleeper", (xr[0], ya, z0), (xr[1], yb, z1), "sleeper", .01)
    for sx in (-1, 1):
        xa, xb = sorted((sx * S, sx * (S - t)))
        colbox("Edge", (xa, -S, 0), (xb, S, 2 * h), "wood_thick")
    for sy in (-1, 1):
        ya, yb = sorted((sy * S, sy * (S - t)))
        colbox("Edge", (-S + t, ya, 0), (S - t, yb, 2 * h), "wood_thick")
    # corner seats (triangular boards)
    for sx in (-1, 1):
        for sy in (-1, 1):
            pts = [(sx * (S - .02), sy * (S - .02)), (sx * (S - t - .3), sy * (S - .02)), (sx * (S - .02), sy * (S - t - .3))]
            if sx * sy < 0:
                pts = pts[::-1]
            prism("Corner_Seat", pts, "Z", 2 * h - .004, 2 * h + .026, "wood", .004)
    # sand: a flat fill with a low mound
    box("Sand", (-S + t, -S + t, .0), (S - t, S - t, .17), "sand", .0, col="sand")
    lathe("Sand_Mound", [(0, .17), (.5, .17), (.3, .26), (0, .3)], "sand", 16).data.transform(
        Matrix.Translation((.35, .25, 0)))
    # the bucket on its side and a spade
    cyl("Bucket", .07, .14, (0, 0, 0), "pg_ochre", "Z", 14, .004, r2=.09, mtx=at((-.4, -.3, .17 + .075), 30, 90, 0))
    sweep("Bucket_Handle", [(-.47, -.38, .25), (-.42, -.34, .32), (-.35, -.27, .25)], .006, "steel", 5)
    obox("Spade_Blade", (.12, .14, .01), at((.15, -.55, .18), 20, 0, 0), "pg_teal", .003)
    sweep("Spade_Handle", [(.15, -.47, .18), (.35, -.12, .2)], .012, "pg_teal", 6)
    leaves(26, (-1.0, -1.0, 1.0, 1.0), 23, z=.17)
    leaves(10, (-1.45, -1.45, 1.45, 1.45), 29, avoid=(-1.2, -1.2, 1.2, 1.2))


def build_play_tower():
    """A small play tower: a 1.2 m deck on four posts at 1.2 m, a pitched clay roof, a rope climbing net up the +X
    side, a ladder at the back, an ochre slide down the front, rails and a sage panel with a porthole."""
    play_mats()
    s, pz, H = .6, 1.2, 2.5
    for sx in (-1, 1):
        for sy in (-1, 1):
            box("Post", (sx * s - .055, sy * s - .055, 0), (sx * s + .055, sy * s + .055, H + .09), "post", .01,
                col="wood_thick")
            footing(sx * s, sy * s, .2, .04)
    box("Deck", (-s - .045, -s - .045, pz - .07), (s + .045, s + .045, pz - .01), "wood", .006, col="wood_thick")
    for k in range(7):
        y = -s + k * (2 * s) / 6
        box("Deck_Board", (-s, y - .075, pz - .01), (s, y + .075, pz), "wood", .002)
    # back panel with a porthole frame (+Y)
    box("Panel", (-s + .055, s - .02, pz + .05), (s - .055, s + .02, pz + .85), "pg_sage", .02, col="plastic")
    ring = [(.16 * math.cos(2 * math.pi * k / 16), s - .03, pz + .48 + .16 * math.sin(2 * math.pi * k / 16))
            for k in range(16)]
    sweep("Porthole", ring, .025, "pg_ochre", 8, closed=True)
    # rails on -X
    for z in (pz + .45, pz + .85):
        box("Rail", (-s - .02, -s + .055, z - .025), (-s + .02, s - .055, z + .025), "pg_sage", .008)
    colbox("Rail", (-s - .03, -s, pz), (-s + .03, s, pz + .88), "sheet_metal")
    for sx in (-1, 1):
        top = [(0, -s - .25, H + .4), (sx * (s + .25), -s - .25, H), (sx * (s + .25), s + .25, H), (0, s + .25, H + .4)]
        verts = top + [(x, y, z - .05) for x, y, z in top]
        BL.prism_mesh("Roof", verts, "pg_clay", RB.R)
        co = C.col_mesh("Roof", verts, [(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)],
                        "plastic")
        co.parent = RB.R
    box("Ridge", (-.06, -s - .27, H + .37), (.06, s + .27, H + .42), "pg_ochre", .01)
    # rope net up the +X side: from a ground bar to the deck edge
    gx = s + 1.0
    sweep("Net_Ground_Bar", [(gx, -s, .1), (gx, s, .1)], .03, "pg_sage", 8)
    for k in range(6):
        y = -s + .05 + k * (2 * s - .1) / 5
        sweep("Net_Rope", [(gx, y, .1), (s, y, pz)], .012, "rope", 5)
    for k in range(1, 5):
        f = k / 5
        x = gx + (s - gx) * f
        z = .1 + (pz - .1) * f
        sweep("Net_Rope", [(x, -s + .05, z), (x, s - .05, z)], .012, "rope", 5)
    for sy in (-1, 1):
        box("Net_Stake", (gx - .03, sy * s - .03, 0), (gx + .03, sy * s + .03, .14), "post", .006)
    nv = [(s, -s, pz - .015), (gx, -s, .085), (gx, s, .085), (s, s, pz - .015)]
    nv = nv + [(x, y, z + .03) for x, y, z in nv]
    co = C.col_mesh("Net", nv, [(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)],
                    "fabric")
    co.parent = RB.R
    # slide down the front (-Y)
    ang = math.radians(33)
    L = (pz - .3) / math.sin(ang)
    m = Matrix.Translation((0, -s - .045, pz - .01)) @ Matrix.Rotation(ang, 4, "X") @ Matrix.Translation((0, -L / 2, -.02))
    obox("Slide_Chute", (.48, L, .03), m, "pg_ochre", .01, "plastic")
    for sx in (-1, 1):
        obox("Slide_Wall", (.03, L, .16), m @ Matrix.Translation((sx * .255, 0, .065)), "pg_ochre", .012)
    run = L * math.cos(ang)
    ey = -s - .045 - run
    obox("Slide_Run_Out", (.48, .45, .03), at((0, ey - .21, .28)), "pg_ochre", .01, "plastic")
    for sx in (-1, 1):
        box("Slide_Leg", (sx * .2 - .025, ey - .4, 0), (sx * .2 + .025, ey - .35, .28), "pg_sage", .006)
    # ladder at the back (+Y)
    for sx in (-1, 1):
        a, b = (sx * .22, s + .7, .03), (sx * .22, s + .055, pz)
        sweep("Ladder_Rail", [a, b], .028, "pg_sage", 8)
        beam_col("Ladder", a, b, .05, "sheet_metal")
    for k in range(1, 4):
        p = Vector((0, s + .7, 0)).lerp(Vector((0, s + .055, pz)), k / 4)
        box("Ladder_Step", (-.22, p.y - .05, p.z - .015), (.22, p.y + .05, p.z + .015), "wood", .004)
    leaves(20, (-1.0, -1.8, 1.4, 1.2), 37)


def build_safety_tiles():
    """Rubber safety tiles, 2 x 2 m: sixteen 0.5 m tiles in faded terracotta and green, one missing (dirt beneath),
    one lifted at a corner; leaves on top. A ground prop: walk on it."""
    play_mats()
    addmat("tile_clay", "SafetyTileClay", "plastic", "fibercement_panel", (.42, .19, .12), rough=.95)
    addmat("tile_green", "SafetyTileGreen", "plastic", "fibercement_panel", (.20, .27, .17), rough=.95)
    addmat("dirt", "Dirt", "soil", "worn_dirt")
    th = .045
    for i in range(4):
        for j in range(4):
            x0, y0 = -1 + i * .5, -1 + j * .5
            mat = "tile_clay" if (i + j) % 2 else "tile_green"
            if (i, j) == (2, 1):
                box("Dirt", (x0 + .02, y0 + .02, 0), (x0 + .48, y0 + .48, .012), "dirt", .004)
                continue
            if (i, j) == (0, 3):
                m = Matrix.Translation((x0 + .5, y0, 0)) @ Matrix.Rotation(math.radians(7), 4, "Y") @ \
                    Matrix.Translation((-.25, .25, th / 2))
                obox("Tile_Lifted", (.497, .497, th), m, mat, .008)
                continue
            box("Tile", (x0 + .0015, y0 + .0015, 0), (x0 + .4985, y0 + .4985, th), mat, .008)
    colbox("Tiles", (-1, -1, 0), (1, 1, th), "plastic")
    leaves(24, (-.95, -.95, .95, .95), 41, z=th, avoid=(0, -.5, .5, 0))


# ============================================================================================== garden
FOL_NAMES = []


def leaf_proxy(key, name, phys):
    """The FOL_ proxy material: the old Showhome's painted hedge leaves (what the LOW preset and offline renders show;
    the game swaps in its hedge material by the M_V3_FoliageProxy name and grows leaf cards)."""
    m = C.material(name, phys, None, (1, 1, 1), rough=.95)
    m["repeat_m"] = 1.2
    nt = m.node_tree
    bs = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    ti = nt.nodes.new("ShaderNodeTexImage")
    ti.image = bpy.data.images.load(str(ROOT / "assets/maps/showhome/textures/hedge_leaves.png"), check_existing=True)
    nt.links.new(ti.outputs["Color"], bs.inputs["Base Color"])
    BL.M[key] = m
    return m


def garden_mats():
    leaf_proxy("fol_dense", "FoliageProxy", "foliage_dense")
    leaf_proxy("fol_thin", "FoliageProxyThin", "foliage_thin")
    addmat("rose_red", "RoseRed", "foliage_thin", None, (.50, .05, .08), rough=.7)
    addmat("rose_pink", "RosePink", "foliage_thin", None, (.78, .34, .44), rough=.7)
    addmat("rose_white", "RoseWhite", "foliage_thin", None, (.86, .83, .76), rough=.7)
    addmat("rose_dead", "RoseDead", "foliage_thin", None, (.24, .13, .07), rough=.85)
    addmat("stem", "RoseStem", "wood_thin", None, (.16, .12, .06), rough=.85)
    addmat("mulch", "BarkMulch", "soil", "bark_mulch")
    addmat("soilv2", "BedSoil", "soil", "garden_soil")


def fol(name, lo, hi, kind="bush", bevel=.14, density=1.0, tint="sage_hedge", col=True, mtx=None):
    """A FOL_ volume the game dresses with its leaf cards (its shape is the leaf silhouette), plus a foliage COL_."""
    phys = "foliage_dense" if kind in ("hedge", "bush") else "foliage_thin"
    mat = "fol_dense" if phys == "foliage_dense" else "fol_thin"
    nm = "FOL_%s_%s" % (kind, name)
    if mtx is None:
        ob = box(nm, lo, hi, mat, bevel)
    else:
        size = tuple(Vector(hi) - Vector(lo))
        ob = obox(nm, size, mtx, mat, bevel)
    ob["foliage"] = kind
    ob["density"] = density
    ob["tint"] = tint
    ob["render_proxy"] = "plain silhouette; the game grows the leaves"
    if col:
        if mtx is None:
            colbox("Foliage_" + name, lo, hi, phys)
        else:
            co = C.col_mesh("Foliage_" + name, box_corners(tuple(Vector(hi) - Vector(lo)), mtx), BOX_FACES, phys)
            co.parent = RB.R
    FOL_NAMES.append(ob.name)
    return ob


def bloom(p, n, mat, size=1.0):
    """One rose: a small rosette facing along n, on a short stem back into the leaves."""
    n = Vector(n).normalized()
    q = n.to_track_quat("Z", "Y")
    m = Matrix.Translation(p) @ q.to_matrix().to_4x4() @ Matrix.Scale(size, 4)
    prof = [(0, -.01), (.03, .0), (.045, .02), (.032, .042), (.012, .05), (0, .046)]
    ob = lathe("Rose", prof, mat, 7)
    ob.data.transform(m)
    sweep("Rose_Stem", [tuple(p - n * .07), tuple(p)], .005, "stem", 4, caps=False)
    return ob


def blooms_on(lo, hi, count, seed, mats=("rose_red", "rose_red", "rose_pink"), dead=.15, sides="xyz", out=.02,
              zmin=None):
    """Roses scattered over a FOL box's top and side faces, set `out` beyond the volume's surface."""
    from mathutils.bvhtree import BVHTree
    rng = random.Random(seed)
    lo, hi = Vector(lo), Vector(hi)
    zmin = lo.z + .15 if zmin is None else zmin
    # the leaf surfaces: every FOL_ volume made so far (rounded), so roses sit on them, not on their bounding box
    verts, polys = [], []
    for name in FOL_NAMES:
        ob = bpy.data.objects[name]
        mw = ob.matrix_world
        base = len(verts)
        verts += [mw @ v.co for v in ob.data.vertices]
        polys += [[base + i for i in f.vertices] for f in ob.data.polygons]
    bvh = BVHTree.FromPolygons(verts, polys)
    for k in range(count):
        face = rng.choice(sides)
        if face == "z":
            p = Vector((rng.uniform(lo.x + .1, hi.x - .1), rng.uniform(lo.y + .1, hi.y - .1), hi.z + out))
            n = Vector((rng.uniform(-.3, .3), rng.uniform(-.3, .3), 1))
        elif face == "x":
            sx = rng.choice((-1, 1))
            p = Vector((hi.x + out if sx > 0 else lo.x - out, rng.uniform(lo.y + .08, hi.y - .08),
                        rng.uniform(zmin, hi.z - .1)))
            n = Vector((sx, rng.uniform(-.3, .3), rng.uniform(0, .4)))
        else:
            sy = rng.choice((-1, 1))
            p = Vector((rng.uniform(lo.x + .08, hi.x - .08), hi.y + out if sy > 0 else lo.y - out,
                        rng.uniform(zmin, hi.z - .1)))
            n = Vector((rng.uniform(-.3, .3), sy, rng.uniform(0, .4)))
        mat = "rose_dead" if rng.random() < dead else rng.choice(mats)
        size = rng.uniform(1.1, 1.5)
        n = n.normalized()
        hit = bvh.ray_cast(p + n * 1.5, -n, 3.0)
        if hit[0] is None or hit[0].z < zmin - .1:
            continue
        hn = hit[1].normalized()
        bloom(hit[0] + hn * out, hn, mat, size)


def petals(n, area, seed, mats=("rose_red", "rose_pink"), z=0.0, avoid=None):
    return leaves(n, area, seed, z=z, mats=mats, avoid=avoid)


def rose_bush(scale, seed, mats):
    """A rose bush: woody stems from a mulch ring up into a rounded FOL_bush volume, roses set into its surface,
    a few dead blooms and fallen petals."""
    w, d, h = .9 * scale, .8 * scale, .85 * scale
    z0 = .14 * scale
    r = max(w, d) * .55
    lathe("Mulch", [(0, 0), (r, 0), (r - .04, .018), (0, .022)], "mulch", 14)
    rng = random.Random(seed)
    for k in range(6):
        a = 2 * math.pi * k / 6 + rng.uniform(-.3, .3)
        top = Vector((math.cos(a) * w * .25, math.sin(a) * d * .25, z0 + h * .35))
        sweep("Cane", [(0, 0, .015), (top.x * .3, top.y * .3, z0 * .6), tuple(top)], .012 * max(1, scale * .8),
              "stem", 5)
    lo, hi = (-w / 2, -d / 2, z0), (w / 2, d / 2, z0 + h)
    fol("rose", lo, hi, "bush", bevel=min(.1, min(w, d, h) * .2), density=1.1)
    colbox("Mulch", (-r * .7, -r * .7, 0), (r * .7, r * .7, .02), "soil")
    blooms_on(lo, hi, int(14 * scale * scale) + 6, seed, mats)
    petals(int(6 * scale) + 3, (-r * 1.3, -r * 1.3, r * 1.3, r * 1.3), seed + 1, mats=mats[:2], avoid=(-r, -r, r, r))


def build_rose_bush_small():
    """A small rose bush (0.5 m): deep red roses, a mulch ring."""
    garden_mats()
    rose_bush(.6, 3, ("rose_red", "rose_red", "rose_pink"))


def build_rose_bush():
    """A rose bush (0.9 m): pink and white roses, a few dead blooms, fallen petals."""
    garden_mats()
    rose_bush(1.0, 5, ("rose_pink", "rose_white", "rose_pink"))


def build_rose_bush_large():
    """A large overgrown rose bush (1.4 m): red and pink roses, dead blooms, petals blown around."""
    garden_mats()
    rose_bush(1.5, 9, ("rose_red", "rose_pink", "rose_red"))


def build_rose_arch():
    """A rose arch: weathered sage steel ladder sides and a round top, climbing roses (FOL_climber) up both sides and
    over the top, the walk-through left open."""
    garden_mats()
    play_mats()
    W, D, H = 1.3, .42, 1.85
    hw, hd = W / 2, D / 2
    R = hw
    for sx in (-1, 1):
        for sy in (-1, 1):
            a, b = (sx * hw, sy * hd, 0), (sx * hw, sy * hd, H)
            sweep("Upright", [(sx * hw, sy * hd, 0.0), (sx * hw, sy * hd, H)], .022, "pg_sage", 8)
            beam_col("Upright", (sx * hw, sy * hd, 0), (sx * hw, sy * hd, H), .04, "sheet_metal")
            box("Spike_Plate", (sx * hw - .05, sy * hd - .05, 0), (sx * hw + .05, sy * hd + .05, .012), "steel", .002)
        for k in range(1, 7):
            z = k * H / 7
            sweep("Side_Rung", [(sx * hw, -hd, z), (sx * hw, hd, z)], .012, "pg_sage", 6)
    for sy in (-1, 1):
        arc = [(R * math.cos(math.pi * k / 14), sy * hd, H + R * .6 * math.sin(math.pi * k / 14)) for k in range(15)]
        sweep("Arch", arc, .022, "pg_sage", 8)
        for k in range(14):
            beam_col("Arch", arc[k], arc[k + 1], .04, "sheet_metal")
    for k in range(1, 14, 2):
        a = math.pi * k / 14
        x, z = R * math.cos(a), H + R * .6 * math.sin(a)
        sweep("Top_Rung", [(x, -hd, z), (x, hd, z)], .012, "pg_sage", 6)
    # climbing roses: up the -X side to the top, a tuft on the +X side, a mat over the crown
    fol("rose_side", (-hw - .14, -hd - .1, .08), (-hw + .14, hd + .1, H + .05), "climber", .1, 1.1)
    fol("rose_low", (hw - .13, -hd - .08, .05), (hw + .13, hd + .08, .95), "climber", .1, 1.0)
    crown = Matrix.Translation((-.2, 0, H + R * .45)) @ Matrix.Rotation(math.radians(-18), 4, "Y")
    fol("rose_crown", (-.42, -hd - .1, -.13), (.42, hd + .1, .13), "climber", .1, 1.0, mtx=crown)
    blooms_on((-hw - .14, -hd - .1, .08), (-hw + .14, hd + .1, H + .05), 16, 41, ("rose_pink", "rose_white"), sides="xy")
    blooms_on((hw - .13, -hd - .08, .05), (hw + .13, hd + .08, .95), 6, 42, ("rose_pink", "rose_white"), sides="xy")
    petals(10, (-1.0, -.6, 1.0, .6), 43, mats=("rose_pink", "rose_white"))


def lattice(x0, x1, z0, z1, y, pitch=.15, w=.032, t=.012, mat="wood"):
    """A diagonal timber lattice in the plane Y = y: two layers of slats at +-45 deg, clipped to the rectangle."""
    step = pitch * math.sqrt(2)
    for sgn, dy in ((1, -t / 2 - .0005), (-1, t / 2 + .0005)):
        # lines z = sgn * x + c
        cs = [sgn * -x for x in (x0, x1)]
        c_lo = min(z0 + c for c in cs)
        c_hi = max(z1 + c for c in cs)
        c = c_lo + step / 2
        while c < c_hi:
            pts = []
            for x in (x0, x1):
                z = sgn * x + c
                if z0 - 1e-6 <= z <= z1 + 1e-6:
                    pts.append((x, z))
            for z in (z0, z1):
                x = (z - c) * sgn
                if x0 - 1e-6 <= x <= x1 + 1e-6:
                    pts.append((x, z))
            pts = sorted(set((round(px, 5), round(pz, 5)) for px, pz in pts))
            c += step
            if len(pts) < 2:
                continue
            (xa, za), (xb, zb) = pts[0], pts[-1]
            L = math.hypot(xb - xa, zb - za)
            if L < .05:
                continue
            ang = math.atan2(zb - za, xb - xa)
            m = Matrix.Translation(((xa + xb) / 2, y + dy, (za + zb) / 2)) @ Matrix.Rotation(-ang, 4, "Y")
            obox("Lattice_Slat", (L, t, w), m, mat, .0)


def build_trellis_panel_roses():
    """A trellis panel with a climbing rose: two posts, a framed diagonal timber lattice 1.8 m square, a climber
    (FOL_climber) over its lower two thirds and up one post, roses set into it."""
    garden_mats()
    W, H = 1.8, 1.9
    hw = W / 2
    for sx in (-1, 1):
        box("Post", (sx * (hw + .045) - .045, -.045, 0), (sx * (hw + .045) + .045, .045, H + .05), "post", .008,
            col="wood_thick")
        box("Post_Cap", (sx * (hw + .045) - .055, -.055, H + .05), (sx * (hw + .045) + .055, .055, H + .08), "post", .008)
    zb, zt = .12, H - .02
    for z0, z1 in ((zb, zb + .045), (zt - .045, zt)):
        box("Frame_Rail", (-hw, -.022, z0), (hw, .022, z1), "wood", .004)
    for sx in (-1, 1):
        box("Frame_Stile", (sx * hw - (.045 if sx > 0 else 0), -.022, zb + .045), (sx * hw + (0 if sx > 0 else .045),
                                                                                   .022, zt - .045), "wood", .004)
    lattice(-hw + .045, hw - .045, zb + .045, zt - .045, 0.0, .16)
    colbox("Panel", (-hw, -.022, zb), (hw, .022, zt), "wood_thin")
    fol("rose_climb", (-hw + .05, -.17, .02), (hw - .25, .17, 1.25), "climber", .12, 1.1)
    fol("rose_post", (-hw - .12, -.15, 1.0), (-hw + .35, .15, H + .12), "climber", .1, 1.0)
    blooms_on((-hw + .05, -.17, .02), (hw - .25, .17, 1.25), 18, 51, ("rose_red", "rose_pink"), sides="yyz")
    blooms_on((-hw - .12, -.15, 1.0), (-hw + .35, .15, H + .12), 7, 52, ("rose_red", "rose_pink"), sides="yz", zmin=1.1)
    petals(8, (-1.0, -.5, 1.0, .5), 53, avoid=(-hw, -.2, hw, .2))


def hedge_frame_parts(L=4.0, H=2.91):
    """The hedge frame (same 4.16 x 0.16 x 2.91 m as before): dark posts on steel shoes and concrete pads, a doubled
    header with a cap, knee braces, a base rail."""
    for x in (-L / 2, 0, L / 2):
        box("Frame_Post", (x - .08, -.08, .04), (x + .08, .08, H - .2), "darkpost", .01, col="wood_thick")
        box("Post_Shoe", (x - .085, -.085, .02), (x + .085, .085, .16), "steel", .004)
        box("Post_Pad", (x - .08, -.08, 0), (x + .08, .08, .02), "concrete", .004)
    box("Header", (-L / 2 - .08, -.08, H - .2), (L / 2 + .08, .08, H - .07), "darkpost", .01)
    colbox("Header", (-L / 2 - .08, -.08, H - .2), (L / 2 + .08, .08, H), "wood_thick")
    box("Header_Cap", (-L / 2 - .08, -.075, H - .07), (L / 2 + .08, .075, H), "darkwood", .008)
    for x in (-L / 2, 0, L / 2):
        for sx in (-1, 1):
            if (x <= -L / 2 and sx < 0) or (x >= L / 2 and sx > 0):
                continue
            a = (x + sx * .08, 0, H - .55)
            b = (x + sx * .45, 0, H - .2)
            bar("Knee_Brace", a, b, .07, "darkpost")
            beam_col("Knee_Brace", a, b, .07, "wood_thick")
    box("Base_Rail", (-L / 2 + .08, -.05, .02), (L / 2 - .08, .05, .12), "darkpost", .006, col="wood_thick")


def build_hedge_frame():
    """Rebuilt to the bar with the same 4.16 x 0.16 x 2.91 m envelope (the core map grows its hedge inside it)."""
    garden_mats()
    hedge_frame_parts()


def build_hedge_frame_roses():
    """The hedge frame with its own rose hedge: a FOL_hedge inside the frame (1.1 m deep) with pink and white roses
    on both faces, as on the original Showhome."""
    garden_mats()
    hedge_frame_parts()
    lo, hi = (-1.92, -.55, .12), (1.92, .55, 2.62)
    fol("rose_hedge", lo, hi, "hedge", .12, 1.0)
    blooms_on(lo, hi, 40, 61, ("rose_pink", "rose_white", "rose_pink"), sides="yyz", dead=.1, zmin=.5)
    petals(10, (-2.0, -.9, 2.0, .9), 62, mats=("rose_pink", "rose_white"), avoid=(-2.0, -.56, 2.0, .56))


def timber_frame(W, D, H, posts_x, posts_y, beam_axis="x", rafters=11, rafter_over=.15, post=.18):
    """Posts on steel shoes and concrete pads, two beams with cut ends, rafters with angled tails across them."""
    hw, hd = W / 2, D / 2
    for x in posts_x:
        for y in posts_y:
            box("Post", (x - post / 2, y - post / 2, .06), (x + post / 2, y + post / 2, H - .23), "post", .012,
                col="wood_thick")
            box("Post_Shoe", (x - post / 2 - .006, y - post / 2 - .006, .03), (x + post / 2 + .006, y + post / 2 + .006, .18),
                "steel", .004)
            box("Post_Pad", (x - post / 2 - .03, y - post / 2 - .03, 0), (x + post / 2 + .03, y + post / 2 + .03, .03),
                "concrete", .006)
    # beams along X over each row of posts, with angled ends
    bw, bh = .2, .23
    for y in posts_y:
        pts = [(-hw, H - bh + .08), (-hw + .1, H - bh), (hw - .1, H - bh), (hw, H - bh + .08), (hw, H), (-hw, H)]
        prism("Beam", pts, "Y", y - bw / 2 + .01, y + bw / 2 - .01, "post", .006)
        colbox("Beam", (-hw, y - bw / 2, H - bh), (hw, y + bw / 2, H), "wood_thick")
    # rafters along Y on top of the beams, tails angled
    for k in range(rafters):
        x = -hw + .1 + k * (W - .2) / (rafters - 1)
        y0, y1 = -hd - rafter_over, hd + rafter_over
        pts = [(y0, H + .08), (y0 + .12, H), (y1 - .12, H), (y1, H + .08), (y1, H + .16), (y0, H + .16)]
        prism("Rafter", pts, "X", x - .06, x + .06, "post", .006)
        colbox("Rafter", (x - .06, y0, H), (x + .06, y1, H + .16), "wood_thick")
    return H + .16


def build_pergola():
    """Rebuilt to the bar (same 5.1 x 4.3 x 2.76 m): posts on shoes and pads, beams with cut ends, rafters with angled
    tails, knee braces, a climbing rose up the two back posts and along the back beam; leaves under it."""
    garden_mats()
    W, D, H = 5.0, 4.0, 2.6
    hw, hd = W / 2, D / 2
    px, py = (-hw + .1, hw - .1), (-hd + .1, hd - .1)
    top = timber_frame(W, D, H, px, py, rafters=11, rafter_over=.15)
    for x in px:
        for y in py:
            for sx in (-1, 1):
                if x * sx > 0:
                    continue
                bar("Knee_Brace", (x + sx * .09, y, H - .65), (x + sx * .55, y, H - .23), .08, "post")
    # the climber: up both back posts and along the back beam
    for x in px:
        fol("rose_post%d" % (0 if x < 0 else 1), (x - .22, hd - .32, .08), (x + .22, hd + .12, H - .1), "climber", .1, 1.0,
            col=False)
    fol("rose_beam", (-hw + .1, hd - .3, H - .35), (hw - .1, hd + .14, top + .12), "climber", .1, .9, col=False)
    blooms_on((-hw - .12, hd - .32, .08), (-hw + .32, hd + .12, H - .1), 6, 71, ("rose_white", "rose_pink"), sides="xy",
              zmin=.6)
    blooms_on((-hw + .1, hd - .3, H - .35), (hw - .1, hd + .14, top + .12), 18, 72, ("rose_white", "rose_pink"),
              sides="yz")
    leaves(30, (-hw, -hd, hw, hd), 73)


def build_arbour():
    """Rebuilt to the bar (same 3 x 6 x 2.4 m): an open timber arbour walk with four posts a side, beams, rafters,
    lattice panels on the lower sides, a climbing rose over the roof and down one side; a bench inside."""
    garden_mats()
    W, D, H = 3.0, 6.0, 2.24
    hw, hd = W / 2, D / 2
    # beams run along Y here: build the frame turned (posts in rows at x = +-(hw - .1))
    for x in (-hw + .1, hw - .1):
        for y in (-hd + .1, -hd / 3, hd / 3, hd - .1):
            box("Post", (x - .07, y - .07, .06), (x + .07, y + .07, H - .2), "post", .01, col="wood_thick")
            box("Post_Shoe", (x - .076, y - .076, .03), (x + .076, y + .076, .16), "steel", .004)
            box("Post_Pad", (x - .1, y - .1, 0), (x + .1, y + .1, .03), "concrete", .006)
        pts = [(-hd, H - .2 + .07), (-hd + .1, H - .2), (hd - .1, H - .2), (hd, H - .2 + .07), (hd, H), (-hd, H)]
        prism("Beam", pts, "X", x - .08, x + .08, "post", .006)
        colbox("Beam", (x - .08, -hd, H - .2), (x + .08, hd, H), "wood_thick")
        # lattice panels between the posts on the lower half
        ys = (-hd + .1, -hd / 3, hd / 3, hd - .1)
        for ya, yb in zip(ys, ys[1:]):
            box("Panel_Rail", (x - .03, ya + .07, .9), (x + .03, yb - .07, .95), "wood", .004)
            box("Panel_Rail", (x - .03, ya + .07, .1), (x + .03, yb - .07, .15), "wood", .004)
            colbox("Panel", (x - .03, ya + .07, .1), (x + .03, yb - .07, .95), "wood_thin")
            for k in range(int((yb - ya - .14) / .16)):
                y = ya + .07 + .08 + k * .16
                box("Panel_Slat", (x - .012, y - .016, .15), (x + .012, y + .016, .9), "wood", .0)
    for k in range(13):
        y = -hd + .05 + k * (D - .1) / 12
        pts = [(-hw - .15, H + .07), (-hw - .05, H), (hw + .05, H), (hw + .15, H + .07), (hw + .15, H + .15),
               (-hw - .15, H + .15)]
        prism("Rafter", pts, "Y", y - .04, y + .04, "post", .005)
        colbox("Rafter", (-hw - .15, y - .04, H), (hw + .15, y + .04, H + .15), "wood_thick")
    # the climber over part of the roof and down the -X side
    fol("rose_roof", (-hw + .1, -hd + .6, H + .15), (hw - .3, hd - 1.2, H + .55), "climber", .14, 1.0)
    fol("rose_side", (-hw - .1, -hd + .3, .5), (-hw + .2, hd / 3, H + .1), "climber", .1, 1.0)
    blooms_on((-hw + .1, -hd + .6, H + .15), (hw - .3, hd - 1.2, H + .55), 24, 81, ("rose_red", "rose_pink"), sides="zzxy")
    blooms_on((-hw - .1, -hd + .3, .5), (-hw + .2, hd / 3, H + .1), 10, 82, ("rose_red", "rose_pink"), sides="x", zmin=.7)
    # a bench inside
    box("Bench_Seat", (.55, -1.0, .42), (.95, 1.0, .46), "wood", .006, col="wood_thin")
    for y in (-.85, .85):
        box("Bench_Leg", (.6, y - .04, 0), (.9, y + .04, .42), "post", .006)
    leaves(30, (-hw, -hd, hw, hd), 83)


# ---------------------------------------------------------------------------------------------- raised beds
def bed_plants(lo, hi, seed, n_stalks=4):
    """Overgrown planting over a bed's soil: two or three FOL_bush mounds and a few dried flower stalks."""
    lo, hi = Vector(lo), Vector(hi)
    rng = random.Random(seed)
    w = hi.x - lo.x
    k = 3 if w > 2.0 else 2
    vols = []
    for i in range(k):
        x0 = lo.x + i * w / k + rng.uniform(0, .08)
        x1 = lo.x + (i + 1) * w / k - rng.uniform(0, .08)
        top = lo.z + rng.uniform(.6, 1.0) * (hi.z - lo.z)
        ya = lo.y + rng.uniform(0, .1)
        yb = hi.y - rng.uniform(0, .1)
        # no foliage COL_: bed plants are walk- and shoot-through above the walls (and a placed prop's collision
        # must not carry foliage phys: vetf_sim's fixed-foliage test expects none outside the foliage layer)
        vols.append(fol("bed%d" % i, (x0, ya, lo.z - .01), (x1, yb, top), "bush", min(.08, (top - lo.z) * .3), 1.2,
                        col=False))
    for i in range(n_stalks):
        x, y = rng.uniform(lo.x + .2, hi.x - .2), rng.uniform(lo.y + .15, hi.y - .15)
        h = rng.uniform(.5, .9)
        tip = (x + rng.uniform(-.12, .12), y + rng.uniform(-.1, .1), hi.z + h * .6)
        sweep("Dry_Stalk", [(x, y, lo.z), (x, y, lo.z + h * .5), tip], .009, "stem", 5)
        cyl("Seed_Head", .045, .03, tip, "rose_dead", "Z", 10, .006)
    return vols


def build_raised_planter():
    """Rebuilt to the bar (same 2.4 x 1.2 x 0.48 m; placed in the gardens): stained timber boards between corner
    posts, a mitred cap rail, soil, and overgrown planting (FOL_bush) with dried stalks."""
    garden_mats()
    W, D, H = 2.4, 1.2, .48
    hw, hd = W / 2, D / 2
    p, t = .09, .045
    for sx in (-1, 1):
        for sy in (-1, 1):
            box("Corner_Post", (sx * hw - (p if sx > 0 else 0), sy * hd - (p if sy > 0 else 0), 0),
                (sx * hw + (0 if sx > 0 else p), sy * hd + (0 if sy > 0 else p), H - .04), "post", .006)
    for k in range(3):
        z0, z1 = .01 + k * .143, .01 + (k + 1) * .143 - .004
        for sy in (-1, 1):
            ya, yb = sorted((sy * (hd - .012), sy * (hd - .012 - t)))
            box("Board", (-hw + p, ya, z0), (hw - p, yb, z1), "darkwood", .003)
        for sx in (-1, 1):
            xa, xb = sorted((sx * (hw - .012), sx * (hw - .012 - t)))
            box("Board", (xa, -hd + p, z0), (xb, hd - p, z1), "darkwood", .003)
    for sy in (-1, 1):
        ya, yb = sorted((sy * (hd + .012), sy * (hd - .1)))
        box("Cap", (-hw - .012, ya, H - .04), (hw + .012, yb, H), "darkpost", .006)
    for sx in (-1, 1):
        xa, xb = sorted((sx * (hw + .012), sx * (hw - .1)))
        box("Cap", (xa, -hd + .1, H - .04), (xb, hd - .1, H), "darkpost", .006)
    box("Soil", (-hw + .06, -hd + .06, 0), (hw - .06, hd - .06, H - .1), "soilv2", .0)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - .07)))
        colbox("Wall", (-hw, ya, 0), (hw, yb, H), "wood_thick")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - .07)))
        colbox("Wall", (xa, -hd + .07, 0), (xb, hd - .07, H), "wood_thick")
    colbox("Soil", (-hw + .07, -hd + .07, 0), (hw - .07, hd - .07, H - .1), "soil")
    bed_plants((-hw + .1, -hd + .1, H - .1), (hw - .1, hd - .1, H + .45), 91, 3)


def build_raised_green_bed():
    """Rebuilt to the bar (same 4 x 2 x 0.45 m, soil top at 0.355 m): chamfered precast concrete walls, a 45 mm timber
    rim, soil, and overgrown planting (FOL_bush) with dried sunflower stalks."""
    garden_mats()
    W, D, H = 4.0, 2.0, .45
    hw, hd = W / 2, D / 2
    t = .1
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        box("Wall", (-hw, ya, 0), (hw, yb, H - .045), "concrete", .02, col="concrete")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        box("Wall", (xa, -hd + t, 0), (xb, hd - t, H - .045), "concrete", .02, col="concrete")
    for sy in (-1, 1):
        ya, yb = sorted((sy * (hd + .01), sy * (hd - t - .01)))
        box("Rim", (-hw - .01, ya, H - .045), (hw + .01, yb, H), "wood", .006)
    for sx in (-1, 1):
        xa, xb = sorted((sx * (hw + .01), sx * (hw - t - .01)))
        box("Rim", (xa, -hd + t + .01, H - .045), (xb, hd - t - .01, H), "wood", .006)
    box("Soil", (-hw + t, -hd + t, 0), (hw - t, hd - t, .355), "soilv2", .0, col="soil")
    bed_plants((-1.8, -.8, .355), (1.8, .8, .85), 93, 5)
    RB.R["soil_top_m"] = .355
    RB.R["foliage_local_min"] = [-1.8, -.8, .36]
    RB.R["foliage_local_max"] = [1.8, .8, .85]
    RB.R["foliage_baked"] = True


def build_raised_bed_sleeper():
    """A raised bed of three stacked timber sleepers with staggered corners, soil, overgrown planting."""
    garden_mats()
    addmat("sleeper", "Sleeper", "wood_thick", "wood_boards_stained", (.62, .55, .48))
    W, D = 2.4, 1.2
    hw, hd = W / 2, D / 2
    t, h = .2, .1
    for layer in range(3):
        z0, z1 = layer * h, (layer + 1) * h - .003
        long_through = layer % 2 == 0
        for sy in (-1, 1):
            ya, yb = sorted((sy * hd, sy * (hd - t)))
            xr = (-hw, hw) if long_through else (-hw + t, hw - t)
            box("Sleeper", (xr[0], ya, z0), (xr[1], yb, z1), "sleeper", .012)
        for sx in (-1, 1):
            xa, xb = sorted((sx * hw, sx * (hw - t)))
            yr = (-hd + t, hd - t) if long_through else (-hd, hd)
            box("Sleeper", (xa, yr[0], z0), (xb, yr[1], z1), "sleeper", .012)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        colbox("Wall", (-hw, ya, 0), (hw, yb, 3 * h), "wood_thick")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        colbox("Wall", (xa, -hd + t, 0), (xb, hd - t, 3 * h), "wood_thick")
    box("Soil", (-hw + t, -hd + t, 0), (hw - t, hd - t, .26), "soilv2", .0, col="soil")
    bed_plants((-hw + t + .02, -hd + t + .02, .26), (hw - t - .02, hd - t - .02, .75), 95, 3)


def build_raised_bed_steel():
    """A weathered (corten) steel raised bed: 6 mm rusted walls with a rolled top edge and corner seams, soil, and
    overgrown planting."""
    garden_mats()
    texmat("corten", "Corten", "sheet_metal", "worn_paint.png", (.46, .20, .085), .8, .6)
    W, D, H = 2.0, 1.0, .6
    hw, hd = W / 2, D / 2
    t = .006
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - t)))
        box("Wall", (-hw, ya, 0), (hw, yb, H - .015), "corten", .0, col="sheet_metal")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        box("Wall", (xa, -hd + t, 0), (xb, hd - t, H - .015), "corten", .0, col="sheet_metal")
    rim = [(-hw, -hd, H - .015), (hw, -hd, H - .015), (hw, hd, H - .015), (-hw, hd, H - .015)]
    pts = []
    for (a, b) in zip(rim, rim[1:] + rim[:1]):
        pts += [Vector(a).lerp(Vector(b), f) for f in (0, .02, .98)]
    sweep("Rolled_Edge", [tuple(p) for p in pts], .015, "corten", 8, closed=True)
    for sx in (-1, 1):
        for sy in (-1, 1):
            box("Seam", (sx * hw - .012, sy * hd - .012, 0), (sx * hw + .012, sy * hd + .012, H - .03), "corten", .004)
    box("Brace", (-.004, -hd + t, .2), (.004, hd - t, .24), "corten", .0)
    box("Soil", (-hw + t, -hd + t, 0), (hw - t, hd - t, .52), "soilv2", .0, col="soil")
    bed_plants((-hw + .05, -hd + .05, .52), (hw - .05, hd - .05, .98), 97, 3)


def build_raised_bed_brick():
    """A brick raised bed: real stretcher-bond brick courses proud of recessed mortar, a concrete coping, soil and
    overgrown planting."""
    garden_mats()
    addmat("brick_a", "BrickClay", "brick", "fibercement_clay_weathered", (.85, .62, .55), rough=.85)
    addmat("brick_b", "BrickClayDark", "brick", "fibercement_clay_weathered", (.66, .44, .38), rough=.85)
    addmat("mortar", "Mortar", "brick", "concrete_smooth", (.80, .78, .72), rough=.9)
    W, D = 1.8, 1.0
    hw, hd = W / 2, D / 2
    bl, bh, bt, j = .215, .065, .1025, .01
    courses = 7
    H = courses * (bh + j)
    rng = random.Random(5)
    # mortar cores, 4 mm behind the brick faces on both sides
    for sy in (-1, 1):
        ya, yb = sorted((sy * (hd - .004), sy * (hd - bt + .004)))
        box("Mortar", (-hw + .004, ya, 0), (hw - .004, yb, H), "mortar", .0)
    for sx in (-1, 1):
        xa, xb = sorted((sx * (hw - .004), sx * (hw - bt + .004)))
        box("Mortar", (xa, -hd + bt, 0), (xb, hd - bt, H), "mortar", .0)

    def run(axis, a0, a1, c0, c1, z, offset):
        pos = a0 - offset
        while pos < a1 - .02:
            s0, s1 = max(pos, a0), min(pos + bl, a1)
            if s1 - s0 > .04:
                mat = "brick_b" if rng.random() < .3 else "brick_a"
                if axis == "x":
                    box("Brick", (s0 + j / 2, c0, z), (s1 - j / 2, c1, z + bh), mat, .0)
                else:
                    box("Brick", (c0, s0 + j / 2, z), (c1, s1 - j / 2, z + bh), mat, .0)
            pos += bl + j
    for c in range(courses):
        z = c * (bh + j) + j / 2
        off = 0 if c % 2 == 0 else (bl + j) / 2
        for sy in (-1, 1):
            ya, yb = sorted((sy * hd, sy * (hd - bt)))
            run("x", -hw, hw, ya, yb, z, off)
        for sx in (-1, 1):
            xa, xb = sorted((sx * hw, sx * (hw - bt)))
            run("y", -hd + bt, hd - bt, xa, xb, z, off + .05)
    for sy in (-1, 1):
        ya, yb = sorted((sy * (hd + .02), sy * (hd - bt - .02)))
        box("Coping", (-hw - .02, ya, H), (hw + .02, yb, H + .05), "concrete", .01)
    for sx in (-1, 1):
        xa, xb = sorted((sx * (hw + .02), sx * (hw - bt - .02)))
        box("Coping", (xa, -hd + bt + .02, H), (xb, hd - bt - .02, H + .05), "concrete", .01)
    for sy in (-1, 1):
        ya, yb = sorted((sy * hd, sy * (hd - bt)))
        colbox("Wall", (-hw, ya, 0), (hw, yb, H + .05), "brick")
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - bt)))
        colbox("Wall", (xa, -hd + bt, 0), (xb, hd - bt, H + .05), "brick")
    box("Soil", (-hw + bt, -hd + bt, 0), (hw - bt, hd - bt, H - .06), "soilv2", .0, col="soil")
    bed_plants((-hw + bt + .03, -hd + bt + .03, H - .06), (hw - bt - .03, hd - bt - .03, H + .4), 99, 2)


# ============================================================================================== street
def socket(name, pos):
    """A wire attach point (an empty the map or a wire span can snap to)."""
    return C.empty("POLE_SOCKET_" + name, pos, RB.R)


def street_mats():
    addmat("pole_concrete", "PoleConcrete", "concrete", "concrete_smooth", (.86, .84, .80))
    addmat("insulator", "Insulator", "plastic", None, (.30, .19, .13), rough=.3)
    addmat("cable", "Cable", "plastic", None, (.03, .03, .035), rough=.6)
    addmat("transformer", "TransformerGrey", "sheet_metal", "truck_paint_white", (.42, .46, .42), rough=.55)
    addmat("plate_blank", "BlankPlate", "sheet_metal", None, (.62, .60, .54), rough=.5)


def pin_insulator(x, y, z, name):
    """A brown porcelain pin insulator on a steel pin, its wire groove (the socket) at z + .085."""
    cyl("Insulator_Pin", .012, .05, (x, y, z + .025), "steel", "Z", 6)
    lathe("Insulator", [(0, .04), (.035, .04), (.05, .06), (.03, .075), (.045, .1), (.022, .12), (0, .125)],
          "insulator", 10).data.transform(Matrix.Translation((x, y, z)))
    socket(name, (x, y, z + .085))


def stay(top, anchor):
    """A guy stay: a steel wire from the pole to a ground anchor rod with a yellow guard sleeve."""
    top, anchor = Vector(top), Vector(anchor)
    sweep("Stay_Wire", [tuple(top), tuple(anchor + Vector((0, 0, .25)))], .008, "steel", 6)
    sweep("Stay_Rod", [tuple(anchor + Vector((0, 0, .25))), tuple(anchor + Vector((0, 0, .02)))], .014, "steel", 6)
    guard_a = top.lerp(anchor + Vector((0, 0, .25)), .78)
    sweep("Stay_Guard", [tuple(guard_a), tuple(anchor + Vector((0, 0, .26)))], .03, "yellow", 8)
    box("Stay_Anchor", (anchor.x - .12, anchor.y - .12, 0), (anchor.x + .12, anchor.y + .12, .04), "concrete", .01)
    beam_col("Stay", tuple(top), tuple(anchor + Vector((0, 0, .02))), .02, "sheet_metal")


def concrete_pole(H=6.33, r0=.15, r1=.095):
    """A tapered spun-concrete pole with a footing collar, step bolts, a blank number plate and a cable riser."""
    lathe("Pole", [(0, 0), (r0, 0), (r1, H), (0, H)], "pole_concrete", 14)
    lathe("Pole_Cap", [(0, H - .01), (r1 + .012, H - .01), (r1 + .012, H + .025), (0, H + .03)], "steel", 14)
    lathe("Footing_Collar", [(0, 0), (r0 + .08, 0), (r0 + .06, .22), (0, .22)], "concrete", 14)
    for k in range(9):
        z = 2.4 + k * .38
        r = r0 + (r1 - r0) * z / H
        sx = 1 if k % 2 else -1
        sweep("Step_Bolt", [(sx * (r - .01), 0, z), (sx * (r + .12), 0, z)], .013, "steel", 6)
    r = r0 + (r1 - r0) * 2.6 / H
    box("Number_Plate", (-.07, -r - .006, 2.5), (.07, -r + .01, 2.7), "plate_blank", .002)
    sweep("Cable_Riser", [(r * .4, -r - .02, .1), (r * .4, -(r0 + (r1 - r0) * 4.4 / H) - .02, 4.4)], .025, "cable", 8)
    pts = [((r0 + .01) * math.cos(2 * math.pi * k / 12), (r0 + .01) * math.sin(2 * math.pi * k / 12)) for k in range(12)]
    pts1 = [((r1 + .01) * math.cos(2 * math.pi * k / 12), (r1 + .01) * math.sin(2 * math.pi * k / 12)) for k in range(12)]
    vs = [(x, y, 0) for x, y in pts] + [(x, y, H + .03) for x, y in pts1]
    fs = [tuple(reversed(range(12))), tuple(range(12, 24))] + [(k, (k + 1) % 12, 12 + (k + 1) % 12, 12 + k) for k in range(12)]
    co = C.col_mesh("Pole", vs, fs, "concrete")
    co.parent = RB.R


def crossarm(z, half, pole_r):
    """A galvanised channel crossarm along X with two V braces to the pole and four pin insulators."""
    box("Crossarm", (-half, -.045, z), (half, .045, z + .09), "steel", .006, col="sheet_metal")
    for sx in (-1, 1):
        bar("Arm_Brace", (sx * .55, 0, z), (sx * (pole_r + .005), 0, z - .55), .04, "steel")
    box("Arm_Clamp", (-pole_r - .02, -pole_r - .02, z - .02), (pole_r + .02, pole_r + .02, z + .1), "steel", .006)
    for k, x in enumerate((-half + .1, -.35, .35, half - .1)):
        pin_insulator(x, 0, z + .09, "Wire_%d" % k)


def build_utility_pole():
    """Rebuilt to the bar (same position and 6.4 m height: the core map's wires end at the pole top, Z 6.4): a tapered
    spun-concrete pole, a top pin insulator whose groove is at Z 6.4 (POLE_SOCKET_Wire_Top), a galvanised crossarm
    with V braces and four pin insulators (POLE_SOCKET_Wire_0-3), a fuse box on a cable riser, step bolts, a blank
    number plate and a footing collar."""
    street_mats()
    H = 6.33
    concrete_pole(H)
    lathe("Top_Insulator", [(0, H + .03), (.04, H + .03), (.05, H + .05), (.03, H + .07), (.045, H + .1), (.02, H + .13),
                            (0, H + .135)], "insulator", 10)
    socket("Wire_Top", (0, 0, 6.40))
    crossarm(6.0, .78, .1)
    r = .15 + (.095 - .15) * 4.65 / H
    box("Fuse_Box", (-.17, -r - .26, 4.35), (.17, -r - .02, 4.95), "transformer", .02, col="sheet_metal")
    box("Fuse_Box_Door", (-.15, -r - .27, 4.38), (.15, -r - .26, 4.92), "transformer", .006)
    box("Fuse_Box_Bracket", (-.06, -r - .03, 4.5), (.06, r * .2, 4.8), "steel", .004)
    leaves(10, (-.6, -.6, .6, .6), 101, avoid=(-.25, -.25, .25, .25))


def build_utility_pole_transformer():
    """The concrete pole with a pole-mounted transformer can on a bracket, bushings with drop leads to fuse cutouts on
    the crossarm, a guy stay to a ground anchor, and the same wire sockets (top at Z 6.4)."""
    street_mats()
    H = 6.33
    concrete_pole(H)
    lathe("Top_Insulator", [(0, H + .03), (.04, H + .03), (.05, H + .05), (.03, H + .07), (.045, H + .1), (.02, H + .13),
                            (0, H + .135)], "insulator", 10)
    socket("Wire_Top", (0, 0, 6.40))
    crossarm(6.0, .78, .1)
    # the transformer can on the +Y side
    r = .15 + (.095 - .15) * 5.0 / H
    cy = r + .32
    lathe("Transformer_Can", [(0, 4.75), (.28, 4.75), (.30, 4.8), (.30, 5.45), (.27, 5.52), (0, 5.55)], "transformer",
          20).data.transform(Matrix.Translation((0, cy, 0)))
    for k in range(6):
        a = 2 * math.pi * k / 6
        box("Cooling_Fin", (.29 * math.cos(a) - .012, cy + .29 * math.sin(a) - .012, 4.85),
            (.29 * math.cos(a) + .012, cy + .29 * math.sin(a) + .012, 5.4), "transformer", .004)
    box("Can_Bracket", (-.12, r - .01, 4.95), (.12, cy - .27, 5.35), "steel", .006)
    for x in (-.12, .12):
        lathe("Bushing", [(0, 5.54), (.035, 5.54), (.03, 5.6), (.04, 5.62), (.025, 5.68), (0, 5.69)], "insulator",
              8).data.transform(Matrix.Translation((x, cy, 0)))
        sweep("Drop_Lead", [(x, cy, 5.69), (x * 2.5, cy * .5, 5.95), (x * 4.4, 0, 6.09)], .008, "cable", 5)
    RB.ngon_prism_col("Transformer", 0, cy, .31, 4.75, 5.55, "sheet_metal", 12)
    stay((0, .1, 5.7), (0, 2.1, 0))
    leaves(10, (-.6, -.6, .6, .6), 103, avoid=(-.25, -.25, .25, .25))


def build_utility_pylon():
    """Rebuilt to the bar (the old Showhome's zipline pylon, same layout): a chamfered square concrete mast on a footing,
    a 2 m service pad at Z 4.0 (galvanised frame, grating, yellow toe boards) on brackets, step bolts up the -X
    face, a crossarm with two insulators, the zipline anchor clamp on +X at Z 6.3 (POLE_SOCKET_Zipline), a
    transformer box on +Y with a cable, and a guy stay to the -X side."""
    street_mats()
    h = .25
    H = 6.6
    prism("Mast", [(-h + .03, -h), (h - .03, -h), (h, -h + .03), (h, h - .03), (h - .03, h), (-h + .03, h), (-h, h - .03),
                   (-h, -h + .03)], "Z", 0, H, "pole_concrete", .006, col="concrete")
    box("Footing", (-h - .12, -h - .12, 0), (h + .12, h + .12, .3), "concrete", .02, col="concrete")
    box("Mast_Cap", (-h + .02, -h + .02, H), (h - .02, h - .02, H + .03), "steel", .004)
    # the service pad
    box("Pad_Frame", (-1.0, -1.0, 3.85), (1.0, 1.0, 3.93), "steel", .01, col="sheet_metal")
    box("Pad_Grating", (-.985, -.985, 3.93), (.985, .985, 3.995), "graphite", .004, col="sheet_metal")
    for k in range(9):
        u = -.9 + k * .225
        box("Grating_Bar", (u - .012, -.985, 3.995), (u + .012, .985, 4.0), "steel", .0)
    for (a, b, c, d) in ((-1.0, -1.0, 1.0, -.95), (-1.0, .95, 1.0, 1.0), (-1.0, -.95, -.95, .95), (.95, -.95, 1.0, .95)):
        box("Toe_Board", (a, b, 3.995), (c, d, 4.1), "yellow", .006)
    for ang in (0, 90, 180, 270):
        rot = Matrix.Rotation(math.radians(ang), 4, "Z")
        bar("Pad_Bracket", tuple(rot @ Vector((h, 0, 3.2))), tuple(rot @ Vector((.85, 0, 3.85))), .07, "steel")
    for k in range(10):
        z = 1.9 + k * .42
        if 3.7 < z < 4.2:
            continue
        sy = .09 if k % 2 else -.09
        sweep("Step_Bolt", [(-h, sy, z), (-h - .14, sy, z)], .014, "steel", 6)
    # crossarm N-S with two insulators
    box("Crossarm", (-.07, -.85, 5.82), (.07, .85, 5.96), "steel", .01, col="sheet_metal")
    for k, y in enumerate((-.72, .72)):
        lathe("Insulator", [(0, 0), (.045, 0), (.06, .05), (.04, .08), (.06, .12), (.04, .15), (.06, .19), (.03, .24),
                            (0, .24)], "insulator", 10).data.transform(Matrix.Translation((0, y, 5.96)))
        socket("Wire_%d" % k, (0, y, 6.17))
    # the zipline anchor on +X
    box("Zipline_Clamp", (h, -.11, 6.18), (h + .12, .11, 6.42), "graphite", .02, col="sheet_metal")
    cyl("Zipline_Eye", .04, .08, (h + .16, 0, 6.3), "graphite", "X", 10, .004)
    socket("Zipline", (h + .2, 0, 6.3))
    # transformer box on +Y and its cable
    box("Transformer_Box", (-.23, h, 4.85), (.23, h + .26, 5.5), "transformer", .03, col="sheet_metal")
    box("Box_Band", (-.235, h - .002, 4.95), (.235, h + .265, 5.03), "yellow", .006)
    sweep("Box_Cable", [(.12, h + .15, 4.85), (.12, h + .15, 4.6), (.1, h + .03, 4.3), (.1, h + .03, .3)], .022, "cable", 6)
    stay((-h, 0, 6.0), (-2.4, 0, 0))
    leaves(14, (-1.2, -1.2, 1.2, 1.2), 105, avoid=(-.4, -.4, .4, .4))


# ============================================================================================== heat pump
def hole_plate(name, x0, x1, z0, z1, cx, cz, r, y0, y1, mat, n=40):
    """A flat plate in the XZ plane (from y0 to y1) with a round hole: a closed mesh (front, back, the hole's wall and
    the rim), its outline sampled on rays from the hole centre so the corners stay square."""
    angs = [2 * math.pi * k / n for k in range(n)]
    for x, z in ((x0, z0), (x1, z0), (x1, z1), (x0, z1)):
        angs.append(math.atan2(z - cz, x - cx) % (2 * math.pi))
    angs = sorted(set(round(a, 6) for a in angs))
    outer, inner = [], []
    for a in angs:
        dx, dz = math.cos(a), math.sin(a)
        ts = []
        if dx > 1e-9:
            ts.append((x1 - cx) / dx)
        if dx < -1e-9:
            ts.append((x0 - cx) / dx)
        if dz > 1e-9:
            ts.append((z1 - cz) / dz)
        if dz < -1e-9:
            ts.append((z0 - cz) / dz)
        t = min(ts)
        outer.append((cx + dx * t, cz + dz * t))
        inner.append((cx + dx * r, cz + dz * r))
    m = len(angs)
    verts = []
    for y in (y0, y1):
        verts += [(x, y, z) for x, z in outer]
        verts += [(x, y, z) for x, z in inner]
    fo, fi, bo, bi = 0, m, 2 * m, 3 * m
    faces = []
    for k in range(m):
        q = (k + 1) % m
        faces.append((fo + k, fi + k, fi + q, fo + q))          # front ring
        faces.append((bo + k, bo + q, bi + q, bi + k))          # back ring
        faces.append((fi + k, bi + k, bi + q, fi + q))          # hole wall
        faces.append((fo + k, fo + q, bo + q, bo + k))          # outer rim
    ob = C.mesh(name, verts, faces, BL.M[mat], None)
    ob.parent = RB.R
    finish_mesh(ob, 0, smooth=30)
    return ob


def annulus_y(name, cx, cz, r0, r1, y0, y1, mat, n=40):
    """A round tube along Y (inner radius r0, outer r1) from y0 to y1, closed."""
    verts = []
    for y in (y0, y1):
        for r in (r1, r0):
            verts += [(cx + r * math.cos(2 * math.pi * k / n), y, cz + r * math.sin(2 * math.pi * k / n))
                      for k in range(n)]
    fo, fi, bo, bi = 0, n, 2 * n, 3 * n
    faces = []
    for k in range(n):
        q = (k + 1) % n
        faces += [(fo + k, fi + k, fi + q, fo + q), (bo + k, bo + q, bi + q, bi + k), (fi + k, bi + k, bi + q, fi + q),
                  (fo + k, fo + q, bo + q, bo + k)]
    ob = C.mesh(name, verts, faces, BL.M[mat], None)
    ob.parent = RB.R
    finish_mesh(ob, 0, smooth=40)
    return ob


def wall_leaf(p, ang, mat, w=.05):
    """A leaf standing in the XZ plane (stuck in a grille), turned by ang about Y."""
    pts = [(-w, 0), (0, -w * .55), (w, 0), (0, w * .55)]
    m = Matrix.Translation(p) @ Matrix.Rotation(math.radians(ang), 4, "Y") @ Matrix.Rotation(math.radians(90), 4, "X")
    return prism("Leaf", pts, "Z", -.0015, .0015, mat, mtx=m)


def build_heat_pump():
    """Rebuilt to the bar (user playtest: the old one was a flat white box with a painted fan and louvres). Same id
    and 2.0 x 1.0 x 1.2 m footprint, front at -Y, back to the wall at +Y. An outdoor heat pump on a concrete slab:
    rubber pads under galvanised rails, a white steel case with a top panel; the fan sits behind a recessed round
    grille (real rings and spokes) in a shroud, its blades, hub and motor bracket behind; the evaporator coil at the
    back behind a wire guard; deep louvred side panels; a service panel with screws on the compressor side; brass
    service valves and the line set (an insulated suction line, a copper liquid line and a power cable) running into a
    wall collar; a condensate hose. Abandoned: leaves caught in the grille and on the lid, dirt streaks down the
    front, a stain on the slab."""
    street_mats()
    addmat("hp_white", "HeatPumpWhite", "sheet_metal", "truck_paint_white", (.80, .79, .74), rough=.5)
    addmat("hp_dark", "GrilleGrey", "sheet_metal", None, (.09, .095, .10), rough=.45)
    addmat("hp_coil", "CoilFins", "sheet_metal", "metal_corrugated_site", (.24, .25, .24), rough=.5)
    addmat("copper", "Copper", "sheet_metal", None, (.55, .30, .17), rough=.35, metal=.6)
    addmat("brass", "Brass", "sheet_metal", None, (.58, .45, .20), rough=.35, metal=.6)
    addmat("foam_black", "PipeInsulation", "fabric", None, (.03, .03, .032), rough=.9)
    addmat("hp_collar", "WallCollar", "plastic", None, (.76, .75, .70), rough=.5)
    addmat("dirt_streak", "DirtStreak", "sheet_metal", None, (.36, .33, .27), rough=.9)
    addmat("footing", "FootingConcrete", "concrete", "concrete_smooth", (.85, .83, .78))
    addmat("rubber", "Rubber", "plastic", None, (.035, .035, .038), rough=.85)
    # slab, pads, rails
    box("Slab", (-1, -.5, 0), (1, .5, .08), "footing", .012, col="concrete")
    for y in (-.22, .2):
        for x in (-.75, -.25, .25, .75):
            box("Pad", (x - .05, y - .045, .08), (x + .05, y + .045, .095), "rubber", .004)
        box("Rail", (-.85, y - .04, .095), (.85, y + .04, .13), "steel", .004)
    prism("Stain", [(-.75, .1), (-.55, .06), (-.42, .2), (-.5, .38), (-.72, .4), (-.8, .26)], "Z", .08, .0812, "dirt_streak")
    # the case
    X0, X1, YF, YB, Z0, Z1 = -.95, .95, -.4, .38, .13, 1.15
    t = .015
    box("Base_Pan", (X0, YF, Z0), (X1, YB, Z0 + .03), "hp_white", .004)
    zb = Z0 + .03
    cx, cz, r = -.33, .655, .36
    hole_plate("Front_Fan", X0 + t, .3, zb, Z1, cx, cz, r, YF, YF + t, "hp_white", 32)
    box("Front_Service", (.3, YF, zb), (X1 - t, YF + t, Z1), "hp_white", .003)
    box("Divider", (.28, YF + t, zb), (.3, YB - .02, Z1), "hp_white", .002)
    box("Back_Service", (.3, YB - .015, zb), (X1 - t, YB, Z1), "hp_white", .003)
    box("Top", (X0 - .015, YF - .015, Z1), (X1 + .015, YB + .015, Z1 + .05), "hp_white", .012)
    # deep louvred sides: a frame round an opening, angled blades, a dark plate behind
    for sx in (-1, 1):
        xa, xb = sorted((sx * X1, sx * (X1 - t)))
        oy0, oy1, oz0, oz1 = YF + .1, YB - .12, .34, 1.0
        box("Side", (xa, YF, zb), (xb, YB, oz0), "hp_white", .003)
        box("Side", (xa, YF, oz1), (xb, YB, Z1), "hp_white", .003)
        box("Side", (xa, YF, oz0), (xb, oy0, oz1), "hp_white", .003)
        box("Side", (xa, oy1, oz0), (xb, YB, oz1), "hp_white", .003)
        pa, pb = sorted((sx * (X1 - .06), sx * (X1 - .066)))
        box("Louvre_Back", (pa, oy0, oz0), (pb, oy1, oz1), "hp_dark", .0)
        for k in range(9):
            z = oz0 + .04 + k * (oz1 - oz0 - .06) / 8
            m = Matrix.Translation((sx * (X1 - .032), (oy0 + oy1) / 2, z)) @ Matrix.Rotation(math.radians(-sx * 38), 4, "Y")
            obox("Louvre", (.006, oy1 - oy0, .07), m, "hp_white", .0)
        # the blades' rear edges rest on the back plate's reveal: short mullions tie them to the frame
        for y in (oy0 + .004, oy1 - .004):
            box("Louvre_Mullion", (min(pa, sx * (X1 - .003)), y - .004, oz0), (max(pa, sx * (X1 - .003)), y + .004, oz1),
                "hp_white", .0)
    # inside the fan bay: a dark coil at the back (seen through the fan) and the wire guard behind it
    box("Coil", (X0 + t, YB - .08, zb), (.28, YB - .03, Z1), "hp_coil", .0)
    box("Fan_Bay_Floor", (X0 + t, YF + t, zb), (.28, YB - .08, zb + .005), "hp_dark", .0)
    for k in range(13):
        z = zb + .04 + k * .075
        box("Guard_Wire", (X0 + .01, YB - .03, z - .004), (.29, YB - .022, z + .004), "hp_dark", .0)
    for x in (-.7, -.35, 0.0):
        box("Guard_Upright", (x - .006, YB - .03, zb), (x + .006, YB - .02, Z1), "hp_dark", .0)
    # the shroud, the recessed grille, the fan and its motor bracket
    annulus_y("Shroud", cx, cz, r, r + .018, YF + t - .002, YF + .16, "hp_dark", 32)
    gy = YF + .03
    for rr in (.07, .13, .19, .25, .31, .355):
        sweep("Grille_Ring", [(cx + rr * math.cos(2 * math.pi * k / 28), gy, cz + rr * math.sin(2 * math.pi * k / 28))
                              for k in range(28)], .0045, "hp_dark", 4, closed=True, caps=False)
    for k in range(8):
        a = 2 * math.pi * (k + .5) / 8
        tube("Grille_Spoke", (cx + .07 * math.cos(a), gy, cz + .07 * math.sin(a)),
             (cx + .362 * math.cos(a), gy, cz + .362 * math.sin(a)), .005, "hp_dark", 4)
    cyl("Grille_Badge", .07, .008, (cx, gy, cz), "hp_white", "Y", 20)
    fy = YF + .2
    cyl("Fan_Hub", .075, .07, (cx, fy, cz), "hp_dark", "Y", 18, .01)
    for k in range(3):
        a = math.radians(30 + k * 120)
        m = (Matrix.Translation((cx, fy, cz)) @ Matrix.Rotation(-a, 4, "Y") @ Matrix.Translation((.2, 0, 0))
             @ Matrix.Rotation(math.radians(32), 4, "X"))
        obox("Fan_Blade", (.25, .008, .17), m, "plastic_dark" if "plastic_dark" in BL.M else "hp_dark", .004)
    cyl("Motor", .1, .1, (cx, fy + .09, cz), "hp_dark", "Y", 18, .008)
    for k in range(4):
        a = math.radians(45 + k * 90)
        bar("Motor_Bracket", (cx + .08 * math.cos(a), fy + .12, cz + .08 * math.sin(a)),
            (cx + .372 * math.cos(a), YF + .155, cz + .372 * math.sin(a)), .02, "hp_dark")
    # service panel with screws, a recessed grip and a blank plate
    box("Service_Panel", (.34, YF - .01, .22), (.91, YF, 1.1), "hp_white", .004)
    for x in (.37, .88):
        for z in (.25, .66, 1.07):
            cyl("Screw", .009, .006, (x, YF - .012, z), "steel", "Y", 6)
    box("Grip", (.55, YF - .012, .92), (.7, YF - .009, .95), "hp_dark", .0)
    box("Rating_Plate", (.5, YF - .012, .3), (.75, YF - .009, .42), "plate_blank" if "plate_blank" in BL.M else "bone",
        .0)
    # service valves and the line set into the wall collar at the back (+Y)
    box("Valve_Bracket", (X1, .1, .26), (X1 + .02, .3, .36), "steel", .003)
    for y in (.15, .25):
        cyl("Valve", .02, .04, (X1 + .03, y, .31), "brass", "X", 10)
        cyl("Valve_Cap", .013, .02, (X1 + .025, y, .345), "brass", "Z", 8)
    cyl("Wall_Collar", .08, .02, (.9, .49, .46), "hp_collar", "Y", 20, .004)
    sweep("Suction_Line", [(.968, .25, .31), (.966, .29, .31), (.966, .38, .33), (.93, .43, .44), (.92, .45, .46),
                           (.92, .49, .46)], .028, "foam_black", 10)
    sweep("Liquid_Line", [(X1 + .035, .15, .31), (.975, .15, .31), (.978, .36, .3), (.9, .42, .41), (.88, .45, .425),
                          (.88, .49, .425)], .008, "copper", 6)
    sweep("Power_Cable", [(X1, .05, .7), (.975, .07, .66), (.978, .3, .55), (.93, .42, .5), (.91, .45, .49),
                          (.91, .49, .49)], .007, "cable", 6)
    sweep("Drain_Hose", [(-.6, .2, Z0), (-.62, .26, .11), (-.7, .33, .1), (-.78, .3, .086)], .009, "rubber", 6)
    # abandoned: leaves in the grille, on the lid and the slab, dirt streaks
    rng = random.Random(7)
    for k, (adeg, rr) in enumerate(((228, .3), (262, .335), (300, .25), (318, .32))):
        a = math.radians(adeg)
        wall_leaf(Vector((cx + rr * math.cos(a), gy - .005, cz + rr * math.sin(a))), rng.uniform(0, 180),
                  ("leaf_brown", "leaf_ochre")[k % 2], rng.uniform(.04, .05))
    for k in range(5):
        leaves(1, (X0 + .05, YF + .02, X1 - .05, YB - .02), 80 + k, Z1 + .05 + k * .0008)
    for k in range(5):
        leaves(1, (-.92, -.44, .92, -.42), 90 + k, .08 + k * .0008)
    for x, top, low, w in ((-.8, Z1, .72, .03), (.12, Z1, .86, .024)):
        prism("Streak", [(x - w, top), (x + w, top), (x + w * .45, low + .06), (x, low), (x - w * .45, low + .06)],
              "Y", YF - .0016, YF - .0004, "dirt_streak")
    # a rust run from the service panel's lower screw
    prism("Streak", [(.875, .24), (.885, .24), (.884, .16), (.88, .145), (.876, .16)], "Y", YF - .0116, YF - .0102,
          "dirt_streak")
    colbox("Case", (X0 - .015, YF - .015, .08), (X1 + .015, YB + .015, Z1 + .05), "sheet_metal")



# ============================================================================================== driver
SPECS = {
    # id: (category, builder, container, size, tags, note)
    "ammo_crate": ("containers", build_ammo_crate, "ammo_box", "large", (), "olive wooden ammunition crate"),
    "weapon_crate": ("containers", build_weapon_crate, "weapon_case", "large", (), "olive wooden rifle crate"),
    "weapon_case": ("containers", build_weapon_case, "weapon_case", "large", (), "polymer rifle hard case"),
    "toolbox": ("containers", build_toolbox, "toolbox", "small", (), "red steel toolbox"),
    "gang_box": ("containers", build_gang_box, "toolbox", "large", (), "worksite job box"),
    "metal_crate": ("containers", build_metal_crate, "metal_crate", "large", (), "military steel crate"),
    "garage_cabinet": ("containers", build_garage_cabinet, "toolbox", "large", (), "workshop drawer cabinet"),
    "tool_chest": ("containers", build_tool_chest, "toolbox", "large", (), "rolling mechanic's tool chest"),
    "playground_set": ("garden", build_playground_set, None, None, ("playground",), "swing set and slide tower"),
    "see_saw": ("garden", build_see_saw, None, None, ("playground",), "see-saw"),
    "roundabout": ("garden", build_roundabout, None, None, ("playground",), "roundabout"),
    "spring_rider": ("garden", build_spring_rider, None, None, ("playground",), "spring rider pony"),
    "spring_rider_car": ("garden", build_spring_rider_car, None, None, ("playground",), "spring rider car"),
    "climbing_dome": ("garden", build_climbing_dome, None, None, ("playground",), "geodesic climbing dome"),
    "monkey_bars": ("garden", build_monkey_bars, None, None, ("playground",), "monkey bars"),
    "basket_swing": ("garden", build_basket_swing, None, None, ("playground",), "basket swing"),
    "sandpit": ("garden", build_sandpit, None, None, ("playground",), "sandpit"),
    "play_tower": ("garden", build_play_tower, None, None, ("playground",), "play tower with slide and net"),
    "safety_tiles_2m": ("garden", build_safety_tiles, None, None, ("playground",), "rubber safety tiles"),
    "raised_planter": ("garden", build_raised_planter, None, None, (), "timber raised planter"),
    "raised_green_bed": ("garden", build_raised_green_bed, None, None, (), "concrete raised bed"),
    "raised_bed_sleeper": ("garden", build_raised_bed_sleeper, None, None, (), "sleeper raised bed"),
    "raised_bed_steel": ("garden", build_raised_bed_steel, None, None, (), "corten raised bed"),
    "raised_bed_brick": ("garden", build_raised_bed_brick, None, None, (), "brick raised bed"),
    "rose_bush_small": ("garden", build_rose_bush_small, None, None, ("roses",), "small rose bush"),
    "rose_bush": ("garden", build_rose_bush, None, None, ("roses",), "rose bush"),
    "rose_bush_large": ("garden", build_rose_bush_large, None, None, ("roses",), "large rose bush"),
    "rose_arch": ("garden", build_rose_arch, None, None, ("roses",), "rose arch"),
    "trellis_panel_roses": ("garden", build_trellis_panel_roses, None, None, ("roses",), "trellis with a climbing rose"),
    "hedge_frame_roses": ("garden", build_hedge_frame_roses, None, None, ("roses",), "hedge frame with a rose hedge"),
    "hedge_frame": ("garden", build_hedge_frame, None, None, (), "hedge frame"),
    "pergola": ("garden", build_pergola, None, None, ("roses",), "pergola with a climbing rose"),
    "arbour": ("garden", build_arbour, None, None, ("roses",), "arbour walk with a climbing rose"),
    "utility_pole": ("utilities", build_utility_pole, None, None, (), "concrete utility pole"),
    "utility_pole_transformer": ("utilities", build_utility_pole_transformer, None, None, (),
                                 "utility pole with a transformer"),
    "utility_pylon": ("utilities", build_utility_pylon, None, None, (), "zipline pylon with a service pad"),
    "heat_pump": ("utilities", build_heat_pump, None, None, (), "outdoor heat pump on a slab"),
}


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    only = set(argv[argv.index("--only") + 1].split(",")) if "--only" in argv else None
    done = []
    for pid, (cat, fn, container, size, tags, note) in SPECS.items():
        if only and pid not in only:
            continue
        RB.begin(pid, cat, container, size or "medium")
        common_mats()
        FOL_NAMES.clear()
        fn()
        RB.merge_static(keep=set(FOL_NAMES))
        source = ("original procedural, round 2 rebuild 2026-10-11 (assets/props/rebuilds/build_round2.py): " + note)
        entry = RB.save(pid, cat, source, container)
        for t in tags:
            if t not in entry["tags"]:
                entry["tags"].append(t)
        for k in ("soil_top_m", "foliage_local_min", "foliage_local_max", "foliage_baked"):
            if k in RB.R.keys():
                v = RB.R[k]
                entry[k] = list(v) if hasattr(v, "__len__") and not isinstance(v, str) else v
        if FOL_NAMES:
            entry["foliage_volumes"] = sorted(FOL_NAMES)
        C.write(ROOT / "assets/props" / cat / pid / "metadata.json", entry)
        done.append(entry)
        print("ROUND2", pid, entry["triangles"], "tris", entry["collision_volumes"], "volumes",
              [round(v, 2) for v in entry["size_m"]], flush=True)
    RB.merge_catalog(done)
    print("ROUND2_DONE", len(done), flush=True)


if __name__ == "__main__":
    main()
