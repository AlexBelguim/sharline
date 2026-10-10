"""Catalog prop `ammo_box` (containers): the ammo can the user approved, made lootable.

  blender -b --factory-startup -P assets/props/containers/ammo_box/build_ammo_box.py

Rebuilt 2026-10-10 in the prop audit. The old `ammo_box` was a plain olive box whose lid hovered 4 cm above its walls.
This builder reuses the approved reference `assets/props/ammocan/build_ammocan.py`: the same shell, rim, lid, handle,
hinge and latch geometry and the same painted textures (`assets/props/ammocan/textures`). It adds what the catalog
contract needs:
- a separate `OPEN_LID_0` (lid panel, gasket, recess, handle, lid hinge leaves) that turns about the end hinge
  (axis Y, pivot on the hinge barrels); exported cracked 8 deg ("a lid cracked 5-10 deg" = lootable);
- `LOOT_SLOT_0` on the floor inside;
- sheet-metal `COL_` walls, floor and a lid volume that follows the lid;
- export through the v3 library pipeline (`build_library.save_prop`): glb, lod1, collision.json, metadata and the
  merged catalog entry, so maps keep the same id.
Front faces -Y (the long stencilled side); origin at the base centre on Z = 0; metres.
"""
import math
import sys
from pathlib import Path

import bpy
import bmesh
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
sys.path.insert(0, str(ROOT / "assets/maps/showhome_v3"))
import common as C  # noqa: E402
import build_library as BL  # noqa: E402

TEX = ROOT / "assets/props/ammocan/textures"
ANGLE = 8.0                          # exported pose: lid cracked (loot rule 5-10 deg)
PIVOT = Vector((-.266, 0, .335))     # end hinge axis, as in build_ammocan.py


def material(key, phys):
    m = bpy.data.materials.new("M_AMC_" + key)
    m.use_nodes = True
    m.use_backface_culling = True
    nt = m.node_tree
    bs = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    bs.inputs["Base Color"].default_value = (1, 1, 1, 1)
    t = nt.nodes.new("ShaderNodeTexImage")
    t.image = bpy.data.images.load(str(TEX / f"AMC_{key}_basecolor.png"), check_existing=True)
    t.image.colorspace_settings.name = "sRGB"
    nt.links.new(t.outputs["Color"], bs.inputs["Base Color"])
    o = nt.nodes.new("ShaderNodeTexImage")
    o.image = bpy.data.images.load(str(TEX / f"AMC_{key}_orm.png"), check_existing=True)
    o.image.colorspace_settings.name = "Non-Color"
    sep = nt.nodes.new("ShaderNodeSeparateColor")
    nt.links.new(o.outputs["Color"], sep.inputs["Color"])
    nt.links.new(sep.outputs["Green"], bs.inputs["Roughness"])
    nt.links.new(sep.outputs["Blue"], bs.inputs["Metallic"])
    n = nt.nodes.new("ShaderNodeTexImage")
    n.image = bpy.data.images.load(str(TEX / "AMC_flat_normal.png"), check_existing=True)
    n.image.colorspace_settings.name = "Non-Color"
    nm = nt.nodes.new("ShaderNodeNormalMap")
    nt.links.new(n.outputs["Color"], nm.inputs["Color"])
    nt.links.new(nm.outputs["Normal"], bs.inputs["Normal"])
    m["phys"] = phys
    return m


def finish(ob):
    bpy.ops.object.select_all(action="DESELECT")
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob
    for modifier in list(ob.modifiers):
        bpy.ops.object.modifier_apply(modifier=modifier.name)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-8)
    bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=1e-10)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data)
    bm.free()
    for p in ob.data.polygons:
        p.use_smooth = False
    return ob


PARTS, LID_PARTS = [], []


def box(name, size, loc, mat, bevel=.003, segments=1, lid=False):
    bevel = min(bevel, min(size) * .42)
    ob = finish(C.bc.box("AMC_" + name, size, loc=loc, mat=mat, bevel=bevel, segments=segments, smooth=None))
    (LID_PARTS if lid else PARTS).append(ob)
    return ob


def cylinder(name, radius, depth, loc, mat, rot=(90, 0, 0), verts=12):
    ob = finish(C.bc.cylinder("AMC_" + name, radius, depth, loc=loc, rot=rot, verts=verts, mat=mat, bevel=.001,
                              segments=1, smooth=None))
    PARTS.append(ob)
    return ob


def mesh(name, verts, faces, mats, indices=None, lid=False):
    me = bpy.data.meshes.new("AMC_" + name)
    me.from_pydata(verts, [], faces)
    me.update()
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new("AMC_" + name, me)
    bpy.context.scene.collection.objects.link(ob)
    for m in mats:
        me.materials.append(m)
    if indices:
        for p, i in zip(me.polygons, indices):
            p.material_index = i
    (LID_PARTS if lid else PARTS).append(ob)
    return ob


def rounded_rect(w, d, c, z):
    return [(-w/2+c, -d/2, z), (w/2-c, -d/2, z), (w/2, -d/2+c, z), (w/2, d/2-c, z),
            (w/2-c, d/2, z), (-w/2+c, d/2, z), (-w/2, d/2-c, z), (-w/2, -d/2+c, z)]


def ring(name, w, d, thick, z0, z1, m, bevel=0):
    rings = [rounded_rect(w, d, .010, z0), rounded_rect(w, d, .010, z1),
             rounded_rect(w-2*thick, d-2*thick, .006, z1), rounded_rect(w-2*thick, d-2*thick, .006, z0)]
    verts = sum(rings, [])
    faces = []
    for r in range(4):
        a, b = r*8, ((r+1) % 4)*8
        for i in range(8):
            j = (i+1) % 8
            faces.append((a+i, a+j, b+j, b+i))
    ob = mesh(name, verts, faces, [m])
    if bevel:
        C.bc.add_bevel(ob, bevel, 1)
        finish(ob)
    return ob


def shell():
    rings = [rounded_rect(.518, .220, .010, 0), rounded_rect(.534, .236, .012, .009),
             rounded_rect(.534, .236, .012, .326), rounded_rect(.506, .208, .010, .326),
             rounded_rect(.506, .208, .010, .018)]
    verts = sum(rings, [])
    faces, indices = [], []
    for r in range(4):
        for i in range(8):
            j = (i+1) % 8
            faces.append((r*8+i, r*8+j, (r+1)*8+j, (r+1)*8+i))
            indices.append(1 if r >= 2 else 2 if r == 1 and i in (0, 4) else 0)
    faces += [tuple(reversed(range(8))), tuple(range(32, 40))]
    indices += [0, 1]
    return mesh("Body_Shell", verts, faces, [OLIVE, INTERIOR, LABEL], indices)


def bar_between(name, a, b, width, depth, mat, lid=False):
    a, b = Vector(a), Vector(b)
    ob = C.bc.box("AMC_" + name, (width, depth, (b-a).length), loc=(a+b)/2, mat=mat, bevel=.0015, segments=1,
                  smooth=None)
    ob.rotation_euler = (b-a).to_track_quat("Z", "Y").to_euler()
    finish(ob)
    (LID_PARTS if lid else PARTS).append(ob)
    return ob


def end_loop():
    outer = [(-.075, .106), (.075, .106), (.087, .117), (.087, .162), (.075, .175),
             (-.075, .175), (-.087, .162), (-.087, .117)]
    inner = [(-.070, .117), (.070, .117), (.075, .123), (.075, .156), (.069, .164),
             (-.069, .164), (-.075, .156), (-.075, .123)]
    verts = []
    for x, points in ((.284, outer), (.293, outer), (.293, inner), (.284, inner)):
        verts += [(x, y, z) for y, z in points]
    faces = []
    for r in range(4):
        for i in range(8):
            j = (i+1) % 8
            faces.append((r*8+i, r*8+j, ((r+1) % 4)*8+j, ((r+1) % 4)*8+i))
    return mesh("End_Latch_Bail", verts, faces, [METAL])


def uv(obs):
    for ob in obs:
        bpy.ops.object.select_all(action="DESELECT")
        ob.select_set(True)
        bpy.context.view_layer.objects.active = ob
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=.025)
        bpy.ops.object.mode_set(mode="OBJECT")
        if ob.name == "AMC_Body_Shell":
            layer = ob.data.uv_layers.active.data
            for p in ob.data.polygons:
                if p.material_index == 2:
                    for li in p.loop_indices:
                        v = ob.data.vertices[ob.data.loops[li].vertex_index].co
                        x = v.x if p.normal.y < 0 else -v.x
                        layer[li].uv = (.045+.91*(x/.51+.5), .045+.91*((v.z-.009)/.317))


root = BL.begin("ammo_box", "containers", "ammo_box", "small")
root["source_reference"] = "assets/props/ammocan/build_ammocan.py (approved ammo can)"
OLIVE = material("Olive_Paint", "sheet_metal")
LID = material("Lid_Paint", "sheet_metal")
INTERIOR = material("Interior_Paint", "sheet_metal")
LABEL = material("Olive_Stencil", "sheet_metal")
METAL = material("Steel", "sheet_metal")
POLYMER = material("Grip", "plastic")
ACCENT = material("Ochre_Mark", "sheet_metal")

shell()
ring("Top_Rim", .548, .250, .017, .318, .338, LID, .002)
ring("Base_Rolled_Edge", .540, .242, .017, .006, .026, OLIVE, .002)
for x in (-1, 1):
    for y in (-1, 1):
        box(f"Corner_{x}_{y}", (.014, .015, .282), (x*.260, y*.113, .165), LID, .003)
# Lid parts in the lid's own frame: the origin is the hinge axis (PIVOT), +X runs along the lid.
lid_panel = box("Lid_Panel", (.550, .255, .022), (.275, 0, .009), LID, .007, 2, lid=True)
box("Lid_Underside_Recess", (.503, .205, .008), (.276, 0, -.005), INTERIOR, .005, lid=True)
box("Lid_Gasket", (.519, .222, .006), (.275, 0, -.009), POLYMER, .004, lid=True)
for x in (.095, .452):
    box(f"Handle_Mount_{x}", (.054, .067, .009), (x, 0, .024), METAL, .003, lid=True)
    for y in (-.024, .024):
        bar_between(f"Handle_Arm_{x}_{y}", (x, y, .028), (.152 if x < .2 else .395, y, .052), .010, .010, METAL,
                    lid=True)
for y in (-.024, .024):
    box(f"Handle_Rail_{y}", (.243, .010, .010), (.2735, y, .052), METAL, .002, lid=True)
box("Handle_Grip", (.199, .057, .014), (.274, 0, .057), POLYMER, .006, 2, lid=True)
for y in (-.070, .070):
    cylinder(f"Hinge_Barrel_{y}", .010, .054, (-.270, y, .330), METAL)
    box(f"Hinge_Body_Leaf_{y}", (.012, .046, .042), (-.268, y, .303), OLIVE, .002)
    box(f"Hinge_Lid_Leaf_{y}", (.041, .047, .005), (.022, y, -.006), METAL, .002, lid=True)
box("Latch_Plate", (.010, .161, .162), (.273, 0, .222), OLIVE, .006)
box("Latch_Cap", (.021, .181, .023), (.276, 0, .311), LID, .005)
box("Latch_Recess", (.004, .104, .028), (.280, 0, .265), INTERIOR, .002)
box("Latch_Thumb_Tab", (.011, .089, .019), (.285, 0, .269), METAL, .002)
for y in (-.070, .070):
    box(f"Latch_Link_{y}", (.010, .012, .147), (.284, y, .238), METAL, .002)
    cylinder(f"Latch_Pivot_{y}", .008, .009, (.287, y, .180), METAL, rot=(0, 90, 0), verts=10)
end_loop()
box("Latch_Safety_Mark", (.002, .049, .014), (.279, 0, .204), ACCENT, .001)
uv(PARTS + LID_PARTS)

# The lid: Lid_Panel becomes OPEN_LID_0 with its origin on the hinge axis; the other lid parts ride on it.
for ob in PARTS:
    C.parent_keep(ob, root)
lid_panel.name = "OPEN_LID_0"
lid_panel.parent = root
lid_panel.matrix_parent_inverse = Matrix.Identity(4)
lid_panel.location = PIVOT
for ob in LID_PARTS:
    if ob is not lid_panel:
        ob.parent = lid_panel
        ob.matrix_parent_inverse = Matrix.Identity(4)
lid_panel["axis"] = "Y"
lid_panel["ajar"] = -ANGLE
lid_panel["pose"] = "ajar"
lid_panel["pose_unit"] = "degrees"
lid_panel["min_deg"] = -110
lid_panel["max_deg"] = 0
lid_panel["closed_rotation_deg"] = 0
# Collision in the closed pose (root frame), then parented to the lid with its pivot removed.
lid_col = C.col_box("Lid", (PIVOT.x, -.1275, PIVOT.z - .012), (PIVOT.x + .55, .1275, PIVOT.z + .02), "sheet_metal")
lid_col.parent = lid_panel
lid_col.matrix_parent_inverse = Matrix.Identity(4)
lid_col.location = -PIVOT
lid_panel["collision"] = lid_col.name
lid_panel.rotation_euler.y = math.radians(-ANGLE)
# Body collision: four 14 mm walls and the floor (the loot cavity stays open).
for s in (-1, 1):
    C.col_box("Wall_End", (min(s*.253, s*.267), -.118, 0), (max(s*.253, s*.267), .118, .338), "sheet_metal", parent=root)
    C.col_box("Wall_Side", (-.253, min(s*.104, s*.118), 0), (.253, max(s*.104, s*.118), .338), "sheet_metal", parent=root)
C.col_box("Floor", (-.253, -.104, 0), (.253, .104, .018), "sheet_metal", parent=root)
BL.slot(root, (0, 0, .04))
BL.save_prop(root, "ammo_box", "containers", "original procedural (approved ammo can, assets/props/ammocan), "
             "rebuilt as a lootable library prop 2026-10-10", container="ammo_box")
# Keep the other catalog entries: merge this one by id.
import json  # noqa: E402
cat_path = ROOT / "assets/props/catalog.json"
data = json.loads(cat_path.read_text())
data["props"] = [r for r in data["props"] if r["id"] != "ammo_box"] + BL.CATALOG
C.write(cat_path, data)
print("AMMO_BOX_READY", BL.CATALOG[-1]["triangles"], flush=True)
