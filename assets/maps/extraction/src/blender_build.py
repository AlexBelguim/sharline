"""Blender side of the extraction map build: the static kit GLB and the review renders.

    blender -b --factory-startup -P blender_build.py -- --export
    blender -b --factory-startup -P blender_build.py -- --render [view ...] [--samples N] [--res W H]

--export: reads _work/static_meshes.npz (build_map_data.py), makes one object per chunk / material bucket with the
          kit materials (custom property `phys`), exports game/assets/maps/extraction/kit/static.glb and points its
          images at ../textures/<name>.png instead of embedding them (the game and the renders share one copy), and
          saves extraction_static.blend next to the sources.
--render: rebuilds the same scene plus the terrain (2 m grid, the game's land-cover families and tints) and the
          trees (tree_kit.glb as collection instances: LOD0 near the camera, LOD1 elsewhere), lights it like the game
          (sun azimuth 188, elevation 48, the Showhome v3 sky) and renders the review views into ../renders/.
Views: aerial, fields, river, highway, forest, overpass (or `all`).
--vibrant (with --render): the TEXTURE STYLE's VIBRANT look, as the game shows it: every image of a look.ron family
          swapped for its vibrant copy where there is one, and the vibrant tree kit; renders extraction_<view>_vibrant.jpg.
--render landfall --tag <name> [--terrain-step 1]: the ground review views (review_views.py: every crossing, the
          roads, the river, the site edges, the map edge) into ../renders/landfall/<view>_<name>.jpg; step 1 builds the
          render terrain on the game's 1 m grid (default 2 m).
--render finish --tag <name> [--terrain-step 1]: the finish's views (review_views.FINISH: the highway, the fields,
          the paths, the river, the woods, the roadside, plus FINISH_CROSSINGS) into
          ../renders/landfall/finish/<view>_<name>.jpg. Area names pick a subset: fin_hw, fin_fld, fin_path, ...
"""
import json
import math
import os
import struct
import sys

import bpy
import numpy as np
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
GAME = os.path.join(ROOT, "game", "assets", "maps", "extraction")
TEX = os.path.join(GAME, "textures")
WORK = os.path.join(HERE, "..", "_work")
RENDERS = os.path.join(HERE, "..", "renders")
ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
sys.path.insert(0, HERE)

# The kit materials (kept in step with build_map_data.MATERIALS; imported from there would pull in scipy).
MATS = {
    "Asphalt": ((0.62, 0.62, 0.64), "asphalt", 4.0, 0.85, 0.0, "asphalt"),
    "AsphaltDark": ((0.42, 0.42, 0.45), "asphalt", 4.0, 0.85, 0.0, "asphalt"),
    "Gravel": ((0.95, 0.92, 0.86), "gravel_compacted", 2.0, 0.9, 0.0, "gravel"),
    "Dirt": ((0.92, 0.86, 0.78), "worn_dirt", 2.0, 0.95, 0.0, "soil"),
    "Paving": ((0.9, 0.88, 0.85), "paving_slabs", 2.4, 0.8, 0.0, "paving"),
    "Kerb": ((0.85, 0.85, 0.83), "kerb_concrete", 2.0, 0.8, 0.0, "concrete"),
    "Marking": ((1.0, 1.0, 1.0), "road_markings", 2.0, 0.7, 0.0, "asphalt"),
    "Concrete": ((0.66, 0.66, 0.64), "greybox_grid", 4.0, 0.85, 0.0, "concrete"),
    "ConcreteDark": ((0.44, 0.44, 0.43), "greybox_grid", 4.0, 0.85, 0.0, "concrete"),
    "Wall": ((0.80, 0.76, 0.70), "greybox_grid", 4.0, 0.85, 0.0, "concrete"),
    "Brick": ((0.55, 0.30, 0.22), "greybox_grid", 4.0, 0.85, 0.0, "brick"),
    "Roof": ((0.30, 0.22, 0.20), "greybox_grid", 4.0, 0.8, 0.0, "concrete"),
    "Metal": ((0.38, 0.44, 0.50), "greybox_grid", 4.0, 0.55, 0.3, "metal_heavy"),
    "MetalDark": ((0.16, 0.17, 0.19), None, 1.0, 0.6, 0.4, "metal_heavy"),
    "Wood": ((0.42, 0.30, 0.20), "greybox_grid", 4.0, 0.85, 0.0, "wood_thick"),
    "Tank": ((0.86, 0.86, 0.82), "greybox_grid", 4.0, 0.7, 0.0, "concrete"),
    "Accent": ((0.85, 0.55, 0.15), "greybox_grid", 4.0, 0.7, 0.0, "metal_heavy"),
    "CarWhite": ((0.80, 0.80, 0.78), None, 1.0, 0.45, 0.2, "sheet_metal"),
    "CarRed": ((0.55, 0.12, 0.10), None, 1.0, 0.45, 0.2, "sheet_metal"),
    "CarBlue": ((0.14, 0.24, 0.42), None, 1.0, 0.45, 0.2, "sheet_metal"),
    "CarRust": ((0.36, 0.22, 0.14), None, 1.0, 0.7, 0.1, "sheet_metal"),
    "Hay": ((0.78, 0.64, 0.34), None, 1.0, 0.95, 0.0, "foliage_dense"),
    "Water": ((0.10, 0.20, 0.20), None, 1.0, 0.06, 0.0, "water"),
    "Glass": ((0.55, 0.70, 0.78), None, 1.0, 0.1, 0.0, "glass"),
    "Lawn": ((0.80, 0.90, 0.62), "grass_lawn", 2.0, 0.92, 0.0, "grass"),
    "Hedge": ((0.16, 0.26, 0.12), None, 1.0, 0.9, 0.0, "foliage_dense"),
    "Clad": ((0.60, 0.62, 0.50), "greybox_grid", 4.0, 0.85, 0.0, "cladding"),
    # the water treatment plant (plant.py): Showhome v2/v3 texture families and the plant's own (paint_plant.py).
    # Colour factors stay at or below 1: glTF clamps them, so a brighter tint is baked into the texture instead.
    "PConcrete": ((1.0, 1.0, 1.0), "plant_concrete", 2.0, 0.85, 0.0, "concrete"),
    "PConcreteDark": ((0.85, 0.88, 0.9), "concrete_smooth", 2.0, 0.85, 0.0, "concrete"),
    "PConcreteStain": ((1.0, 1.0, 1.0), "plant_concrete_stain", 2.56, 0.85, 0.0, "concrete"),
    "PSlab": ((1.0, 1.0, 1.0), "foundation_slab", 2.4, 0.85, 0.0, "concrete"),
    "PBrick": ((1.0, 1.0, 1.0), "brick_red", 1.2, 0.85, 0.0, "brick"),
    "PSteel": ((1.0, 1.0, 1.0), "steel_painted", 1.0, 0.6, 0.3, "metal_heavy"),
    "PYellow": ((1.0, 1.0, 1.0), "metal_painted_yellow", 2.0, 0.55, 0.0, "metal_heavy"),
    "PPanel": ((1.0, 1.0, 0.95), "fibercement_panel", 2.4, 0.7, 0.0, "cladding"),
    "PPanelBlue": ((0.42, 0.55, 0.66), "fibercement_panel", 2.4, 0.6, 0.0, "metal_heavy"),
    "PFence": ((0.26, 0.4, 0.29), "fibercement_panel", 2.4, 0.6, 0.0, "metal_heavy"),
    "PSheet": ((0.95, 0.97, 1.0), "metal_corrugated_site", 2.0, 0.6, 0.2, "sheet_metal"),
    "PPlaster": ((1.0, 1.0, 1.0), "plaster_interior_stained", 2.0, 0.9, 0.0, "drywall"),
    "PTile": ((0.5, 0.5, 0.48), "tile_floor_grimy", 1.2, 0.8, 0.0, "concrete"),
    "PEgg": ((1.0, 1.0, 1.0), "egg_plates", 1.0, 0.38, 0.55, "metal_heavy"),
    "PAlgae": ((1.0, 1.0, 1.0), "water_scum", 8.0, 0.1, 0.0, "water"),
    "PRoof": ((0.17, 0.18, 0.19), "fibercement_panel", 2.4, 0.85, 0.0, "concrete"),
    "PWoodDesk": ((0.45, 0.33, 0.22), "greybox_grid", 4.0, 0.8, 0.0, "wood_thick"),
    "PPlastic": ((0.86, 0.86, 0.84), None, 1.0, 0.6, 0.0, "plastic"),
    "PSandbag": ((0.62, 0.55, 0.40), None, 1.0, 0.95, 0.0, "sand"),
    # its art pass
    "PGalv": ((1.0, 1.0, 1.0), "metal_scaffold_tube", 1.0, 0.45, 0.6, "metal_heavy"),
    "PGrating": ((1.0, 1.0, 1.0), "steel_grating", 0.5, 0.55, 0.5, "metal_heavy"),
    "PYard": ((1.0, 1.0, 1.0), "concrete_yard", 4.0, 0.85, 0.0, "concrete"),
    "PAsphalt": ((1.0, 1.0, 1.0), "asphalt_aged", 4.0, 0.85, 0.0, "asphalt"),
    "PGravel": ((1.0, 1.0, 1.0), "gravel", 2.0, 0.9, 0.0, "gravel"),
    "PBoard": ((1.0, 1.0, 1.0), "wood_boards_stained", 1.2, 0.85, 0.0, "wood_thin"),
    "PRoofSheet": ((0.48, 0.5, 0.53), "metal_corrugated_site", 2.0, 0.6, 0.3, "sheet_metal"),
    "PWinFrame": ((0.20, 0.21, 0.22), None, 1.0, 0.5, 0.5, "metal_heavy"),
    "PCeiling": ((1.0, 1.0, 1.0), "ceiling_tiles", 2.4, 0.9, 0.0, "drywall"),
    "PConsole": ((1.0, 1.0, 1.0), "console_paint", 1.0, 0.55, 0.1, "metal_heavy"),
    "PMimic": ((1.0, 1.0, 1.0), "mimic_panel", 1.0, 0.5, 0.0, "metal_heavy"),
    "PSign": ((1.0, 1.0, 1.0), "plant_signs", 1.0, 0.5, 0.2, "sheet_metal"),
    "PPalette": ((1.0, 1.0, 1.0), "plant_palette", 1.0, 0.6, 0.0, "plastic"),
    "PScreen": ((0.03, 0.05, 0.05), None, 1.0, 0.15, 0.0, "glass"),
    "PDecal": ((1.0, 1.0, 1.0), "plant_decals", 1.0, 0.9, 0.0, "concrete"),
    "PPuddle": ((1.0, 1.0, 1.0), "plant_decals", 1.0, 0.04, 0.0, "water"),
    "PWeeds": ((1.0, 1.0, 1.0), "plant_weeds", 1.0, 0.9, 0.0, "foliage_thin"),
    "PMud": ((0.46, 0.42, 0.34), "worn_dirt", 2.0, 0.55, 0.0, "soil"),
    # the container park (container_park.py)
    "PMesh": ((1.0, 1.0, 1.0), "weld_mesh", 1.0, 0.5, 0.5, "metal_heavy"),
    "PStack": ((1.0, 1.0, 1.0), "ewaste_stack", 1.6, 0.6, 0.0, "plastic"),
    "PSignR": ((1.0, 1.0, 1.0), "recycle_signs", 1.0, 0.5, 0.2, "sheet_metal"),
}
# Alpha and emission (glTF: the texture's alpha straight into Alpha exports BLEND, through Math Round MASK).
# Weed cards are single-sided, emitted in both windings with up normals: a double-sided material would flip the
# normals of the back faces in the game and shade half the cards from below.
FLAGS = dict(PDecal=dict(alpha="blend"), PPuddle=dict(alpha="blend"), PWeeds=dict(alpha="mask", cull=True), PMesh=dict(alpha="mask", cull=True),
             PScreen=dict(emit=((0.35, 0.95, 0.75), 1.6)))
# --- storage (self-storage, phase B) ---
import storage_mats  # noqa: E402  (pure data: the site's materials, flags and review views)
MATS.update(storage_mats.MATS)
FLAGS.update(storage_mats.FLAGS)
# --- end storage ---
# --- fill (the extraction fill: art/briefs/extraction_fill/PLAN.md) ---
import fill_mats  # noqa: E402  (pure data: the fill's materials, flags and review views)
MATS.update(fill_mats.MATS)
FLAGS.update(fill_mats.FLAGS)
# --- end fill ---
import dress_mats  # noqa: E402  (Landfall Valley's finish, DIRECTION_LOG 40: path strips, crop and reed cards)
MATS.update(dress_mats.MATS)
FLAGS.update(dress_mats.FLAGS)


def image(name):
    path = os.path.join(TEX, name + ".png")
    if not os.path.exists(path):
        return None
    im = bpy.data.images.load(path, check_existing=True)
    im.name = name
    return im


def kit_material(name):
    col, tex, rep, rough, metal, phys = MATS[name]
    m = bpy.data.materials.new("M_X_" + name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Roughness"].default_value = rough
    bsdf.inputs["Metallic"].default_value = metal
    im = image(tex) if tex else None
    if im:
        ti = nt.nodes.new("ShaderNodeTexImage")
        ti.image = im
        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs[0].default_value = 1.0
        mix.inputs[7].default_value = (*col, 1.0)
        nt.links.new(ti.outputs["Color"], mix.inputs[6])
        nt.links.new(mix.outputs[2], bsdf.inputs["Base Color"])
        nim = image(tex + "_normal")
        if nim:
            nim.colorspace_settings.name = "Non-Color"
            tn = nt.nodes.new("ShaderNodeTexImage")
            tn.image = nim
            nm = nt.nodes.new("ShaderNodeNormalMap")
            nm.inputs["Strength"].default_value = 0.7
            nt.links.new(tn.outputs["Color"], nm.inputs["Color"])
            nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])
    else:
        bsdf.inputs["Base Color"].default_value = (*col, 1.0)
    if name == "Glass":
        bsdf.inputs["Alpha"].default_value = 0.35
    fl = FLAGS.get(name, {})
    if fl.get("alpha") and im:
        if fl["alpha"] == "mask":
            rnd = nt.nodes.new("ShaderNodeMath")
            rnd.operation = "ROUND"
            nt.links.new(ti.outputs["Alpha"], rnd.inputs[0])
            nt.links.new(rnd.outputs[0], bsdf.inputs["Alpha"])
        else:
            nt.links.new(ti.outputs["Alpha"], bsdf.inputs["Alpha"])
            try:
                m.surface_render_method = "BLENDED"
            except (AttributeError, TypeError):
                pass
    if fl.get("cull"):
        m.use_backface_culling = True
    if fl.get("emit"):
        col, strength = fl["emit"]
        bsdf.inputs["Emission Color"].default_value = (*col, 1.0)
        bsdf.inputs["Emission Strength"].default_value = strength
    m["phys"] = phys
    m["repeat_m"] = rep
    return m


def static_objects():
    data = np.load(os.path.join(WORK, "static_meshes.npz"))
    mats = {}
    coll = bpy.data.collections.new("STATIC")
    bpy.context.scene.collection.children.link(coll)
    objs = []
    for name in data["__names__"]:
        name = str(name)
        mat = name.split("_", 3)[3]
        if mat not in mats:
            mats[mat] = kit_material(mat)
        v = data[name + "|v"]
        n = data[name + "|n"]
        uv = data[name + "|uv"]
        f = data[name + "|f"]
        me = bpy.data.meshes.new(name)
        me.vertices.add(len(v))
        me.vertices.foreach_set("co", v.ravel())
        me.loops.add(f.size)
        me.loops.foreach_set("vertex_index", f.ravel())
        me.polygons.add(len(f))
        me.polygons.foreach_set("loop_start", np.arange(0, f.size, 3, dtype=np.int32))
        me.update(calc_edges=True)
        layer = me.uv_layers.new(name="UVMap")
        layer.data.foreach_set("uv", uv[f.ravel()].ravel())
        me.normals_split_custom_set_from_vertices(n.tolist())
        me.polygons.foreach_set("use_smooth", np.ones(len(f), bool))
        me.materials.append(mats[mat])
        ob = bpy.data.objects.new(name, me)
        coll.objects.link(ob)
        objs.append(ob)
    return objs


def externalize(path, rel_dir):
    """Rewrite a GLB so its images are external files `<rel_dir>/<image name>.png` (already on disk), dropping the
    embedded copies."""
    raw = open(path, "rb").read()
    off = 12
    chunks = {}
    while off < len(raw):
        n, t = struct.unpack_from("<II", raw, off)
        chunks[t] = raw[off + 8:off + 8 + n]
        off += 8 + n
    j = json.loads(chunks[0x4E4F534A])
    buf = chunks.get(0x004E4942, b"")
    drop = set()
    for im in j.get("images", []):
        if "bufferView" in im:
            drop.add(im.pop("bufferView"))
            im.pop("mimeType", None)
            im["uri"] = f"{rel_dir}/{im['name']}.png"
    if drop:
        new = bytearray()
        views, remap = [], {}
        for i, v in enumerate(j["bufferViews"]):
            if i in drop:
                continue
            new.extend(b"\0" * ((-len(new)) % 4))
            o = len(new)
            new.extend(buf[v.get("byteOffset", 0):v.get("byteOffset", 0) + v["byteLength"]])
            remap[i] = len(views)
            views.append(dict(v, buffer=0, byteOffset=o))
        for a in j.get("accessors", []):
            if "bufferView" in a:
                a["bufferView"] = remap[a["bufferView"]]
        j["bufferViews"] = views
        j["buffers"] = [{"byteLength": len(new)}]
        buf = bytes(new)
    js = json.dumps(j, separators=(",", ":")).encode()
    js += b" " * ((-len(js)) % 4)
    buf += b"\0" * ((-len(buf)) % 4)
    body = struct.pack("<II", len(js), 0x4E4F534A) + js + struct.pack("<II", len(buf), 0x004E4942) + buf
    open(path, "wb").write(struct.pack("<III", 0x46546C67, 2, 12 + len(body)) + body)


def export(objs):
    out = os.path.join(GAME, "kit", "static.glb")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.export_scene.gltf(filepath=out, export_format="GLB", use_selection=True, export_yup=True,
                              export_normals=True, export_tangents=False, export_extras=True,
                              export_image_format="AUTO", export_materials="EXPORT")
    externalize(out, "../textures")
    print("wrote", out, os.path.getsize(out) // 1024, "KiB")


# ------------------------------------------------------------------ terrain (renders only; the game builds its own)
def terrain_object(step=2):
    T = json.load(open(os.path.join(GAME, "terrain", "terrain.json"), encoding="utf-8"))
    nx, ny = T["nx"], T["ny"]
    x0, y0 = T["origin"]
    enc = T["height"]
    raw = np.fromfile(os.path.join(GAME, "terrain", "height.bin"), "<u2").reshape(ny, nx)
    cover = np.fromfile(os.path.join(GAME, "terrain", "cover.bin"), "u1").reshape(ny - 1, nx - 1)
    H = enc["offset_m"] + raw.astype(np.float64) * enc["scale_m"]
    hole = raw == enc["hole"]
    xs = np.arange(0, nx, step)
    ys = np.arange(0, ny, step)
    sx, sy = len(xs), len(ys)
    Hs = H[np.ix_(ys, xs)]
    Hs[hole[np.ix_(ys, xs)]] = -6.0
    X, Y = np.meshgrid(x0 + xs * T["cell_m"], y0 + ys * T["cell_m"])
    verts = np.column_stack([X.ravel(), Y.ravel(), Hs.ravel()])
    # quads (j, i) -> two triangles split SW-NE, as the game
    jj, ii = np.meshgrid(np.arange(sy - 1), np.arange(sx - 1), indexing="ij")
    v00 = (jj * sx + ii).ravel()
    v10 = v00 + 1
    v01 = v00 + sx
    v11 = v01 + 1
    tris = np.concatenate([np.stack([v00, v10, v11], 1), np.stack([v00, v11, v01], 1)])
    # class at each quad centre (from the 1 m cover), drop quads fully in holes
    cq = cover[np.minimum(ys[:-1, None] + step // 2, ny - 2), np.minimum(xs[None, :-1] + step // 2, nx - 2)].ravel()
    hq = (hole[np.ix_(ys[:-1], xs[:-1])] | hole[np.ix_(ys[:-1], xs[1:])] | hole[np.ix_(ys[1:], xs[:-1])]
          | hole[np.ix_(ys[1:], xs[1:])]).ravel()
    cq2 = np.concatenate([cq, cq])
    keep = ~np.concatenate([hq, hq])
    tris = tris[keep]
    cq2 = cq2[keep]
    classes = {c["id"]: c for c in T["classes"]}
    fams = [f["id"] for f in T["families"]]
    slot_keys = []
    for f in T["families"]:
        for row in ((False, True) if f["rows"] else (False,)):
            slot_keys.append((f["id"], row))
    slot_of = {k: i for i, k in enumerate(slot_keys)}
    lut = np.zeros(256, int)
    tint = np.ones((256, 3))
    for c in range(256):
        k = c & 0x1F
        if k not in classes:
            continue
        fam = classes[k]["family"]
        rows = next(f for f in T["families"] if f["id"] == fam)["rows"]
        lut[c] = slot_of[(fam, bool(c & 0x80) and rows)]
        tint[c] = classes[k]["tint"]
    mi = lut[cq2]
    # per-vertex tint: the class of the quad up-right of each vertex
    cv = cover[np.minimum(ys, ny - 2)[:, None], np.minimum(xs, nx - 2)[None, :]].ravel()
    vcol = np.column_stack([tint[cv], np.ones(len(cv))])
    noise = 0.92 + 0.08 * np.sin(verts[:, 0] * 0.05 + np.cos(verts[:, 1] * 0.043) * 3.0)
    vcol[:, :3] *= noise[:, None]
    me = bpy.data.meshes.new("Terrain")
    me.vertices.add(len(verts))
    me.vertices.foreach_set("co", verts.ravel())
    me.loops.add(tris.size)
    me.loops.foreach_set("vertex_index", tris.ravel())
    me.polygons.add(len(tris))
    me.polygons.foreach_set("loop_start", np.arange(0, tris.size, 3, dtype=np.int32))
    me.update(calc_edges=True)
    me.polygons.foreach_set("material_index", mi.astype(np.int32))
    me.polygons.foreach_set("use_smooth", np.ones(len(tris), bool))
    lv = tris.ravel()
    xy = verts[lv, :2]
    for nm, ang in (("UVxy", 0.0), ("UVrow", 60.0)):
        a = math.radians(ang)
        u = xy[:, 0] * math.cos(a) + xy[:, 1] * math.sin(a)
        v = -xy[:, 0] * math.sin(a) + xy[:, 1] * math.cos(a)
        layer = me.uv_layers.new(name=nm)
        layer.data.foreach_set("uv", np.column_stack([u, v]).ravel())
    layer = me.uv_layers.new(name="UVrowM")
    a = math.radians(-60.0)
    layer.data.foreach_set("uv", np.column_stack([xy[:, 0] * math.cos(a) + xy[:, 1] * math.sin(a),
                                                  -xy[:, 0] * math.sin(a) + xy[:, 1] * math.cos(a)]).ravel())
    ca = me.color_attributes.new("Col", "FLOAT_COLOR", "POINT")
    ca.data.foreach_set("color", vcol.astype(np.float32).ravel())
    for fam, row in slot_keys:
        f = next(q for q in T["families"] if q["id"] == fam)
        me.materials.append(terrain_material(f, row))
    ob = bpy.data.objects.new("Terrain", me)
    bpy.context.scene.collection.objects.link(ob)
    print("terrain", len(verts), "verts", len(tris), "tris")
    return ob


def terrain_material(f, row):
    m = bpy.data.materials.new(f"M_T_{f['id']}{'_rowsM' if row else ''}")
    m.use_nodes = True
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Roughness"].default_value = f["roughness"]
    vc = nt.nodes.new("ShaderNodeVertexColor")
    vc.layer_name = "Col"
    im = image(f["texture"])
    if im:
        uvn = nt.nodes.new("ShaderNodeUVMap")
        uvn.uv_map = ("UVrowM" if row else "UVrow") if f["rows"] else "UVxy"
        mp = nt.nodes.new("ShaderNodeMapping")
        mp.inputs["Scale"].default_value = (1.0 / f["repeat_m"], 1.0 / f["repeat_m"], 1.0)
        nt.links.new(uvn.outputs["UV"], mp.inputs["Vector"])
        ti = nt.nodes.new("ShaderNodeTexImage")
        ti.image = im
        nt.links.new(mp.outputs["Vector"], ti.inputs["Vector"])
        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs[0].default_value = 1.0
        nt.links.new(ti.outputs["Color"], mix.inputs[6])
        nt.links.new(vc.outputs["Color"], mix.inputs[7])
        nt.links.new(mix.outputs[2], bsdf.inputs["Base Color"])
        nim = image(f["texture"] + "_normal")
        if nim:
            nim.colorspace_settings.name = "Non-Color"
            tn = nt.nodes.new("ShaderNodeTexImage")
            tn.image = nim
            nt.links.new(mp.outputs["Vector"], tn.inputs["Vector"])
            nm = nt.nodes.new("ShaderNodeNormalMap")
            nm.uv_map = uvn.uv_map
            nm.inputs["Strength"].default_value = 0.8
            nt.links.new(tn.outputs["Color"], nm.inputs["Color"])
            nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])
    else:
        fallback = dict(grass=(0.42, 0.52, 0.25), wheat=(0.78, 0.64, 0.3), maize=(0.36, 0.46, 0.18),
                        plough=(0.36, 0.26, 0.18), forest=(0.26, 0.24, 0.16), soil=(0.46, 0.38, 0.28),
                        rock=(0.42, 0.42, 0.4), pad=(0.5, 0.5, 0.48))[f["id"]]
        mix = nt.nodes.new("ShaderNodeMix")
        mix.data_type = "RGBA"
        mix.blend_type = "MULTIPLY"
        mix.inputs[0].default_value = 1.0
        mix.inputs[6].default_value = (*fallback, 1.0)
        nt.links.new(vc.outputs["Color"], mix.inputs[7])
        nt.links.new(mix.outputs[2], bsdf.inputs["Base Color"])
    return m


# ------------------------------------------------------------------ trees and Showhome v3 (renders)
# the tree kit's mesh name suffixes: (suffix, LOD collection, material), longest match first
TREE_PARTS = (("_LOD1_LEAVES", "_LOD1", "leaves"), ("_LEAVES", "_LOD0", "leaves"), ("_LOD0", "_LOD0", "bark"),
              ("_LOD1", "_LOD1", "bark"), ("_IMP", "_IMP", "imp"))


def tree_part(name):
    """(variant id, LOD collection key, material) of a tree kit mesh, or None."""
    for suffix, key, mat in TREE_PARTS:
        if name.endswith(suffix):
            return name[: -len(suffix)], key, mat
    return None


def tree_collections():
    """One collection per variant and LOD: LOD0 = bark + leaf cards, LOD1 = bark + its own leaf cards, IMP. The leaves
    use the game's tree leaf sheet. (`_LOD1_LEAVES` is matched before `_LEAVES`: when the kit split LOD1's leaves off,
    they landed in a stray collection and every LOD1 tree in the renders stood bare.)"""
    from build_tree_kit import ATLAS, IMP_ATLAS, IMP_NORMALS, OUT_GLB, TREE_LEAVES, normal_mapped, textured_material
    bpy.ops.import_scene.gltf(filepath=OUT_GLB)              # tree_kit.glb, or tree_kit_vibrant.glb with --vibrant
    mats = dict(bark=textured_material("M_TREE_AtlasR", ATLAS),
                leaves=textured_material("M_TREE_LeavesR", TREE_LEAVES),
                imp=normal_mapped(textured_material("M_TREE_ImpR", IMP_ATLAS, cull_back=True), IMP_NORMALS))
    colls = {}
    root = bpy.data.collections.new("TREE_KIT")
    bpy.context.scene.collection.children.link(root)
    for ob in list(bpy.context.scene.objects):
        if ob.type != "MESH":
            continue
        part = tree_part(ob.name)
        if part is None:
            continue
        vid, key, mat = part
        ob.data.materials.clear()
        ob.data.materials.append(mats[mat])
        ca = ob.data.color_attributes
        if "Col" not in ca and len(ca):
            ca[0].name = "Col"                     # the glTF importer names COLOR_0 "Color"
        c = colls.get(vid + key)
        if c is None:
            c = bpy.data.collections.new("K_" + vid + key)
            root.children.link(c)
            colls[vid + key] = c
        for uc in list(ob.users_collection):
            uc.objects.unlink(ob)
        c.objects.link(ob)
        ob.location = (0, 0, 0)
    root.hide_render = True
    bpy.context.view_layer.layer_collection.children["TREE_KIT"].exclude = True
    return colls


def tree_instances(colls):
    V = json.load(open(os.path.join(GAME, "vegetation.json"), encoding="utf-8"))
    coll = bpy.data.collections.new("TREES")
    bpy.context.scene.collection.children.link(coll)
    out = []
    for vi, x, y, z, yaw, s, c in V["instances"]:
        vid = V["variants"][vi]
        e = bpy.data.objects.new("t", None)
        e.instance_type = "COLLECTION"
        e.instance_collection = colls[vid + "_LOD1"]
        e.location = (x, y, z)
        e.rotation_euler = (0, 0, math.radians(yaw))
        e.scale = (s, s, s)
        coll.objects.link(e)
        out.append((e, vid, np.array([x, y, z])))
    return out


def set_lod(instances, colls, cam_pos, near=110.0):
    for e, vid, p in instances:
        d = np.linalg.norm(p - cam_pos)
        e.instance_collection = colls[vid + ("_LOD0" if d < near else "_LOD1")]


# Catalog lights: a Cycles lamp at each lighting prop in the renders (the game shows their emissive parts).
# prop id: (kind, size m, watts, offset below the prop's origin m)
PROP_LIGHTS = dict(led_panel=("AREA", (1.1, 0.26), 7.0, 0.03), flush_light=("AREA", (0.28, 0.28), 6.0, 0.03),
                   pendant_cage=("POINT", 0.08, 150.0, 0.72), wall_lantern=("POINT", 0.05, 18.0, -0.25))


def showhome_v3(with_v3=True):
    """The real Showhome v3 in its slot, as the game loads it (showhome_full: core + extension kit scenes and their
    props from the reference placements; TDM-only instances left out). Authored in the world frame. The map's own
    catalog props (the treatment plant's, _work/map_props.json from build_map_data.py) are placed with them, and
    lighting props get a lamp. `with_v3` False places only the map's props (faster plant renders)."""
    v3 = os.path.join(ROOT, "game", "assets", "maps", "showhome_v3")
    coll = bpy.data.collections.new("SHOWHOME_V3")
    bpy.context.scene.collection.children.link(coll)
    before = set(bpy.data.objects)
    for glb in (("houses.glb", "ground.glb", os.path.join("extension", "extension.glb")) if with_v3 else ()):
        path = os.path.join(v3, glb)
        if os.path.exists(path):
            bpy.ops.import_scene.gltf(filepath=path)
    for ob in set(bpy.data.objects) - before:
        if ob.name.startswith("EXT_FarField"):
            bpy.data.objects.remove(ob)        # the standalone map's far-field ground; our terrain is the ground
            continue
        for uc in list(ob.users_collection):
            uc.objects.unlink(ob)
        coll.objects.link(ob)
    catalog = {p["id"]: p for p in json.load(open(os.path.join(ROOT, "game", "assets", "props", "catalog.json"),
                                                  encoding="utf-8"))["props"]}
    rows = []
    for f in (("placements.reference.json", os.path.join("extension", "placements.reference.json")) if with_v3 else ()):
        path = os.path.join(v3, f)
        if os.path.exists(path):
            rows += json.load(open(path, encoding="utf-8"))["instances"]
    mp = os.path.join(WORK, "map_props.json")
    if os.path.exists(mp):
        rows += json.load(open(mp, encoding="utf-8"))["instances"]
    kits = {}
    lib = bpy.data.collections.new("V3_PROPS")
    bpy.context.scene.collection.children.link(lib)
    placed = 0
    for row in rows:
        if row.get("mode", "all") not in ("all", "extraction"):
            continue
        desc = catalog.get(row["prop_id"])
        if not desc:
            continue
        if row["prop_id"] not in kits:
            before = set(bpy.data.objects)
            try:
                bpy.ops.import_scene.gltf(filepath=os.path.join(ROOT, "game", "assets", desc["glb"]))
            except Exception as e:
                print("prop failed", row["prop_id"], e)
                kits[row["prop_id"]] = None
                continue
            c = bpy.data.collections.new("P_" + row["prop_id"])
            lib.children.link(c)
            for ob in set(bpy.data.objects) - before:
                for uc in list(ob.users_collection):
                    uc.objects.unlink(ob)
                c.objects.link(ob)
            kits[row["prop_id"]] = c
        c = kits[row["prop_id"]]
        if c is None:
            continue
        e = bpy.data.objects.new("p", None)
        e.instance_type = "COLLECTION"
        e.instance_collection = c
        e.location = tuple(row["position"])
        tilt = row.get("tilt_deg") or [0.0, 0.0]
        e.rotation_euler = (math.radians(tilt[0]), math.radians(tilt[1]), math.radians(row.get("yaw_deg", 0.0)))
        sc_ = row.get("scale", 1.0)
        e.scale = (sc_, sc_, sc_)
        coll.objects.link(e)
        placed += 1
        lamp = PROP_LIGHTS.get(row["prop_id"])
        if lamp:
            kind, size, watts, drop = lamp
            ld = bpy.data.lights.new("L_" + row.get("id", "p"), kind)
            ld.energy = watts
            ld.color = (1.0, 0.88, 0.72)
            if kind == "AREA":
                ld.shape = "RECTANGLE"
                ld.size, ld.size_y = size
            else:
                ld.shadow_soft_size = size
            lo = bpy.data.objects.new("L_" + row.get("id", "p"), ld)
            x, y, z = row["position"]
            if row["prop_id"] == "wall_lantern":
                a = math.radians(row.get("yaw_deg", 0.0))
                x, y = x + math.sin(a) * 0.25, y - math.cos(a) * 0.25
            lo.location = (x, y, z - drop)
            lo.rotation_euler = (0.0, 0.0, math.radians(row.get("yaw_deg", 0.0)))
            coll.objects.link(lo)
    bpy.context.view_layer.layer_collection.children["V3_PROPS"].exclude = True
    print("Showhome v3:", len(coll.objects), "objects,", placed, "props placed", flush=True)


# ------------------------------------------------------------------ render
VIEWS = {
    # name: (eye (x, y, z above ground or absolute 'abs'), target (x, y, z above ground), lens mm)
    "aerial": ((-260.0, -330.0, 560.0, "abs"), (640.0, 560.0, 0.0), 30),
    "fields": ((120.0, 560.0, 1.7), (245.0, 385.0, 5.0), 30),
    "river": ((661.0, 557.0, 1.25, "abs"), (626.0, 380.0, -3.2), 30),
    "highway": ((1092.0, 596.0, 1.7), (1020.0, 705.0, 2.5), 32),
    "forest": ((228.0, 905.0, 1.7), (300.0, 1010.0, 3.0), 26),
    # the Showhome campus's north site hedges (3.4 m) beside the woods, for the TEXTURE STYLE tree comparison
    "woods_hedge": ((300.0, 914.0, 1.7), (430.0, 940.0, 3.0), 24),
    "overpass": ((901.0, 929.0, 4.2, "abs"), (1012.0, 716.0, 1.0), 30),
    "road": ((150.0, 494.5, 1.7), (420.0, 528.0, 2.0), 32),
    "showhome": ((258.0, 676.0, 1.7), (372.0, 664.0, 3.0), 26),
    "showhome_air": ((560.0, 470.0, 120.0, "abs"), (390.0, 720.0, 0.0), 30),
    # the water treatment plant (plant.py); its yard is at -0.68
    "plant_air": ((575.0, 150.0, 120.0, "abs"), (790.0, 300.0, 0.0), 28),
    "plant_weir": ((586.05, 309.31, 1.35, "abs"), (647.4, 313.8, 0.6, "abs"), 24),
    "plant_weir_mid": ((603.0, 309.75, 1.45, "abs"), (640.0, 312.4, 0.3, "abs"), 24),
    "plant_gate": ((857.0, 418.0, 1.7), (850.0, 366.0, 6.0), 26),
    "plant_tanks": ((707.5, 293.0, 2.5, "abs"), (877.0, 311.0, 9.0), 24),
    "plant_eggs": ((893.0, 262.0, 1.7), (877.0, 311.0, 10.0), 22),
    "plant_basin": ((797.0, 357.0, 3.6, "abs"), (804.0, 341.5, -2.9, "abs"), 22),
    "plant_control": ((830.6, 379.6, 8.15, "abs"), (849.0, 356.0, 7.2, "abs"), 17, dict(exposure=0.0)),
    "plant_control_desk": ((843.5, 373.5, 8.1, "abs"), (829.0, 362.0, 7.3, "abs"), 20, dict(exposure=0.0)),
    "plant_pump": ((701.0, 318.0, 1.7), (668.0, 345.0, 5.0), 24),
    # the container park (container_park.py): its pad is at +1.2, the deck at +3.7
    "cp_air": ((757.0, 540.0, 72.0, "abs"), (860.0, 636.0, 0.0), 28),
    "cp_gate": ((857.0, 571.0, 1.7), (857.0, 630.0, 3.0), 26),
    "cp_deck": ((817.0, 659.5, 5.3, "abs"), (872.0, 660.0, 4.4, "abs"), 22),
    "cp_courtyard": ((832.5, 624.0, 2.85, "abs"), (864.0, 637.0, 2.6, "abs"), 19),
    "cp_bays": ((830.5, 650.4, 2.75, "abs"), (876.0, 649.2, 2.3, "abs"), 18, dict(exposure=0.6)),
    "cp_lane": ((897.0, 672.5, 2.9, "abs"), (830.0, 666.0, 2.4, "abs"), 22),
    "plant_server": ((858.6, 371.2, 4.62, "abs"), (848.0, 378.5, 3.9, "abs"), 18),
    "plant_pump_in": ((656.4, 349.0, 1.3, "abs"), (676.0, 336.0, 1.5, "abs"), 19, dict(exposure=1.7)),
}
# --- storage (self-storage, phase B) ---
VIEWS.update(storage_mats.VIEWS)
# --- end storage ---
# --- fill ---
VIEWS.update(fill_mats.VIEWS)
# --- end fill ---
# Landfall Valley's ground review (DIRECTION_LOG 38): `--render landfall` renders these into ../renders/landfall/
import review_views  # noqa: E402  (pure data)
VIEWS.update(review_views.VIEWS)
LANDFALL = list(review_views.VIEWS)
# Landfall Valley's finish (DIRECTION_LOG 40): `--render finish` (or an area prefix such as fin_hw)
VIEWS.update(review_views.FINISH)
FINISH = list(review_views.FINISH) + review_views.FINISH_CROSSINGS
FINISH_RUN = False          # a `--render finish` run writes into renders/landfall/finish/


def ground_z(x, y):
    T = json.load(open(os.path.join(GAME, "terrain", "terrain.json"), encoding="utf-8"))
    raw = np.fromfile(os.path.join(GAME, "terrain", "height.bin"), "<u2").reshape(T["ny"], T["nx"])
    i = int(round(x - T["origin"][0]))
    j = int(round(y - T["origin"][1]))
    v = raw[j, i]
    return T["height"]["offset_m"] + v * T["height"]["scale_m"] if v != T["height"]["hole"] else 0.0


def setup_world(samples, res):
    sc = bpy.context.scene
    sc.render.engine = "CYCLES"
    sc.cycles.device = "CPU"
    sc.cycles.samples = samples
    sc.cycles.use_denoising = True
    sc.cycles.transparent_max_bounces = 24
    sc.cycles.max_bounces = 4
    sc.render.resolution_x, sc.render.resolution_y = res
    sc.render.image_settings.file_format = "JPEG"
    sc.render.image_settings.quality = 88
    sc.view_settings.view_transform = "AgX"
    try:
        sc.view_settings.look = "AgX - Medium Low Contrast"
    except TypeError:
        pass
    w = bpy.data.worlds.new("Sky")
    w.use_nodes = True
    nt = w.node_tree
    bg = next(n for n in nt.nodes if n.type == "BACKGROUND")
    sky = os.path.join(ROOT, "game", "assets", "maps", "showhome_v3", "sky", "sky_equirect.png")
    if os.path.exists(sky):
        te = nt.nodes.new("ShaderNodeTexEnvironment")
        te.image = bpy.data.images.load(sky)
        nt.links.new(te.outputs["Color"], bg.inputs["Color"])
    else:
        bg.inputs["Color"].default_value = (0.62, 0.74, 0.88, 1.0)
    bg.inputs["Strength"].default_value = 0.8
    sc.world = w
    sun = bpy.data.lights.new("Sun", "SUN")
    sun.energy = 3.6
    sun.angle = math.radians(2.0)
    sun.color = (1.0, 0.88, 0.74)
    so = bpy.data.objects.new("Sun", sun)
    sc.collection.objects.link(so)
    az, el = math.radians(188), math.radians(48)
    d = Vector((math.sin(az) * math.cos(el), math.cos(az) * math.cos(el), math.sin(el)))
    so.rotation_euler = (-d).to_track_quat("-Z", "Y").to_euler()
    cam = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
    sc.collection.objects.link(cam)
    sc.camera = cam
    cam.data.clip_start = 0.1
    cam.data.clip_end = 4000
    return cam


def vibrant_images():
    """`--vibrant`: every image in a TEXTURE STYLE family (game/assets/data/look.ron's folder pairs) shows its
    vibrant copy where one exists, as the game does under VIBRANT (the trees come from the vibrant kit already)."""
    import re
    assets = os.path.join(ROOT, "game", "assets")
    text = open(os.path.join(assets, "data", "look.ron"), encoding="utf-8").read()
    pairs = re.findall(r'\(\s*"([^"]+)"\s*,\s*"([^"]+)"\s*\)', text)
    swapped = 0
    for img in bpy.data.images:
        p = os.path.normpath(bpy.path.abspath(img.filepath)).replace("\\", "/")
        for orig, vib in pairs:
            o = os.path.normpath(os.path.join(assets, orig)).replace("\\", "/") + "/"
            if p.startswith(o):
                v = os.path.join(assets, vib, p[len(o):])
                if os.path.exists(v):
                    img.filepath = v
                    img.reload()
                    swapped += 1
                break
    print("vibrant:", swapped, "images swapped", flush=True)


def render(views, samples, res, with_v3=True):
    objs = static_objects()
    terrain_object(int(ARGS[ARGS.index("--terrain-step") + 1]) if "--terrain-step" in ARGS else 2)
    showhome_v3(with_v3)
    colls = tree_collections()
    inst = tree_instances(colls)
    vibrant = "--vibrant" in ARGS
    if vibrant:
        vibrant_images()
    cam = setup_world(samples, res)
    os.makedirs(RENDERS, exist_ok=True)
    for name in views:
        eye, tgt, lens = VIEWS[name][:3]
        opts = VIEWS[name][3] if len(VIEWS[name]) > 3 else {}
        bpy.context.scene.view_settings.exposure = opts.get("exposure", 0.0)
        ex, ey, ez = eye[:3]
        if len(eye) == 3:
            ez = ground_z(ex, ey) + ez
        tz = tgt[2] if len(tgt) > 3 else ground_z(tgt[0], tgt[1]) + tgt[2]
        cam.location = (ex, ey, ez)
        cam.rotation_euler = (Vector((tgt[0], tgt[1], tz)) - Vector((ex, ey, ez))).to_track_quat("-Z", "Y").to_euler()
        cam.data.lens = lens
        set_lod(inst, colls, np.array([ex, ey, ez]), near=0.0 if name == "aerial" else 120.0)
        out = os.path.join(RENDERS, f"extraction_{name}{'_vibrant' if vibrant else ''}.jpg")
        if "--tag" in ARGS:                       # the ground review's before / after pairs
            tag = ARGS[ARGS.index("--tag") + 1]
            sub = ("landfall", "finish") if FINISH_RUN else ("landfall",)
            out = os.path.join(RENDERS, *sub, f"{name}{'_vibrant' if vibrant else ''}_{tag}.jpg")
            os.makedirs(os.path.dirname(out), exist_ok=True)
        bpy.context.scene.render.filepath = out
        bpy.ops.render.render(write_still=True)
        print("rendered", name, flush=True)


def main():
    global FINISH_RUN
    bpy.ops.wm.read_factory_settings(use_empty=True)
    if "--export" in ARGS:
        objs = static_objects()
        export(objs)
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(HERE, "..", "extraction_static.blend"))
    if "--render" in ARGS:
        i = ARGS.index("--render")
        picks = []
        for a in ARGS[i + 1:]:               # the view names up to the first option
            if a.startswith("--"):
                break
            picks.append(a)
        if picks and picks[0] == "finish":
            FINISH_RUN = True
            areas = picks[1:]
            views = [v for v in FINISH if not areas or any(v.startswith(a) for a in areas)]
            picks = []
        else:
            views = []
        views += [a for a in picks if a in VIEWS or a in ("all", "landfall")]
        if "landfall" in views:
            views = [v for v in views if v != "landfall"] + LANDFALL
        if not views or "all" in views:
            views = list(VIEWS)
        samples = int(ARGS[ARGS.index("--samples") + 1]) if "--samples" in ARGS else 40
        res = (1600, 900)
        if "--res" in ARGS:
            k = ARGS.index("--res")
            res = (int(ARGS[k + 1]), int(ARGS[k + 2]))
        bpy.ops.wm.read_factory_settings(use_empty=True)
        render(views, samples, res, with_v3="--no-v3" not in ARGS)


if __name__ == "__main__":
    main()
