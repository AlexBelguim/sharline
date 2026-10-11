"""A before/after strip of the tree kit's LOD switches, for review: the same tree at each switch distance, the
LOD it leaves next to the LOD it becomes (LOD0 | LOD1 at the first switch, LOD1 | impostor at the second), for an
older kit and the current one, each at its own switch distances.

    blender -b --factory-startup -P tree_lod_strip.py -- <older kit dir> <panel dir>
    python tree_lod_strip.py --compose <panel dir> <out.jpg>

The older kit's dir holds its tree_kit.glb, species.json, tree_atlas.png, tree_leaves.png and tree_impostors.png
(and tree_impostors_normal.png if it has one). The current kit is read from game/assets/maps/extraction.

Shading emulates the game's, without shadows: every surface emits its albedo (texture x vertex colour) lit by the
extraction map's sun (map_manifest.json: direction, colour; 9,500 lx against the 900 cd/m2 ambient) and ambient.
Leaves (and the current impostors) take the foliage material's terms (foliage.wgsl: light wrap 0.45,
translucency 0.35 ^ 3, normals never flipped on back faces); bark and the older kit's LOD1 and impostors take plain
Lambert, with the faces and normals their game materials give them (the older LOD1 double-sided with flipped
normals; impostors back-face culled). Cameras stand at eye height (1.7 m), at the switch distance south of the tree
(the sun behind them) or north of it (against the sun), with the game's hip FOV, at twice the pixels of a 1080p
screen."""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", "..", "..", ".."))
GAME = os.path.join(ROOT, "game", "assets", "maps", "extraction")
VFOV = math.radians(70.5)               # the game's hip vertical FOV (render.rs camera_fov, the default settings)
SCALE = 2                               # pixels: twice a 1080p screen's
PX_PER_TAN = 1080 / (2 * math.tan(VFOV / 2)) * SCALE
# (variant, the camera's side of the tree)
ROWS = [("oak_a", "south"), ("oak_a", "north"), ("birch_a", "south"), ("pine_a", "south"), ("hawthorn", "south")]
PANELS = [("LOD0", 0), ("LOD1", 0), ("LOD1", 1), ("IMP", 1)]       # (what, at which switch)
YAW = math.radians(20.0)                # the tree's turn (the impostor planes are seen off-axis, as most are)


def kits(before):
    cur = dict(glb=os.path.join(GAME, "trees", "tree_kit.glb"), species=os.path.join(GAME, "trees", "species.json"),
               tex=os.path.join(GAME, "textures"))
    old = dict(glb=os.path.join(before, "tree_kit.glb"), species=os.path.join(before, "species.json"), tex=before)
    return [("before", old), ("after", cur)]


# ------------------------------------------------------------------ Blender: panels
def render(before, out):
    import bpy
    from mathutils import Vector

    manifest = json.load(open(os.path.join(GAME, "map_manifest.json"), encoding="utf-8"))
    sun = manifest["sun"]
    az, el = math.radians(sun["azimuth_deg"]), math.radians(sun["elevation_deg"])
    to_sun = Vector((math.sin(az) * math.cos(el), math.cos(az) * math.cos(el), math.sin(el)))   # design axes
    sun_rgb = sun["linear_rgb"]
    ambient = 900.0 / (sun["illuminance"] / math.pi)                                         # against the sun
    amb_rgb = [((c + 0.055) / 1.055) ** 2.4 for c in (0.9, 0.92, 1.0)]
    gain = 1.25
    os.makedirs(out, exist_ok=True)

    def image(path, data=False):
        im = bpy.data.images.load(path, check_existing=True)
        if data:
            im.colorspace_settings.name = "Non-Color"
        return im

    def material(name, tex, mode, normal_tex=None, cut=True):
        """mode: foliage (normals never flipped, wrap and translucency), foliage_imp (the same on a normal map,
        back faces culled), standard (Lambert, normals toward the viewer: double-sided), standard_cull (Lambert,
        back faces culled)."""
        m = bpy.data.materials.new(name)
        m.use_nodes = True
        nt = m.node_tree
        for n in list(nt.nodes):
            if n.type != "OUTPUT_MATERIAL":
                nt.nodes.remove(n)
        L = nt.links.new

        def math_node(op, a=None, b=None, c=None):
            n = nt.nodes.new("ShaderNodeMath")
            n.operation = op
            for i, v in enumerate((a, b, c)):
                if v is None:
                    continue
                if isinstance(v, (int, float)):
                    n.inputs[i].default_value = v
                else:
                    L(v, n.inputs[i])
            return n.outputs[0]

        t = nt.nodes.new("ShaderNodeTexImage")
        t.image = image(tex)
        vc = nt.nodes.new("ShaderNodeVertexColor")
        vc.layer_name = ""
        alb = nt.nodes.new("ShaderNodeMix")
        alb.data_type = "RGBA"
        alb.blend_type = "MULTIPLY"
        alb.inputs[0].default_value = 1.0
        L(t.outputs["Color"], alb.inputs[6])
        L(vc.outputs["Color"], alb.inputs[7])
        geo = nt.nodes.new("ShaderNodeNewGeometry")
        if mode == "foliage_imp":
            nm = nt.nodes.new("ShaderNodeNormalMap")
            tn = nt.nodes.new("ShaderNodeTexImage")
            tn.image = image(normal_tex, data=True)
            L(tn.outputs["Color"], nm.inputs["Color"])
            N = nm.outputs["Normal"]
        elif mode == "foliage":
            s = nt.nodes.new("ShaderNodeVectorMath")
            s.operation = "SCALE"
            L(geo.outputs["Normal"], s.inputs[0])
            L(math_node("MULTIPLY_ADD", geo.outputs["Backfacing"], -2.0, 1.0), s.inputs["Scale"])
            N = s.outputs[0]
        else:
            N = geo.outputs["Normal"]
        dot = nt.nodes.new("ShaderNodeVectorMath")
        dot.operation = "DOT_PRODUCT"
        L(N, dot.inputs[0])
        dot.inputs[1].default_value = to_sun
        ndl = dot.outputs["Value"]
        lambert = math_node("MAXIMUM", ndl, 0.0)
        e_sun = lambert
        if mode.startswith("foliage"):
            wrap = 0.45
            wrapped = math_node("SUBTRACT", math_node("MAXIMUM", math_node("MULTIPLY_ADD", ndl, 1 / (1 + wrap),
                                                                           wrap / (1 + wrap)), 0.0), lambert)
            vd = nt.nodes.new("ShaderNodeVectorMath")
            vd.operation = "DOT_PRODUCT"
            L(geo.outputs["Incoming"], vd.inputs[0])
            vd.inputs[1].default_value = -to_sun
            # pow(saturate(dot(-V, L)), 3) * saturate(0.35 - ndl); Incoming points to the viewer, as V does
            back = math_node("MULTIPLY", math_node("POWER", math_node("MAXIMUM", vd.outputs["Value"], 0.0), 3.0),
                             math_node("MINIMUM", math_node("MAXIMUM", math_node("SUBTRACT", 0.35, ndl), 0.0), 1.0))
            e_sun = math_node("ADD", math_node("ADD", lambert, wrapped), math_node("MULTIPLY", back, 0.35))
        # E = ambient x its colour + sun x its colour x the terms
        sun_c = nt.nodes.new("ShaderNodeVectorMath")
        sun_c.operation = "SCALE"
        sun_c.inputs[0].default_value = sun_rgb
        L(e_sun, sun_c.inputs["Scale"])
        light = nt.nodes.new("ShaderNodeVectorMath")
        light.operation = "MULTIPLY_ADD"
        L(sun_c.outputs[0], light.inputs[0])
        light.inputs[1].default_value = (gain, gain, gain)
        light.inputs[2].default_value = [c * ambient * gain for c in amb_rgb]
        col = nt.nodes.new("ShaderNodeMix")
        col.data_type = "RGBA"
        col.blend_type = "MULTIPLY"
        col.inputs[0].default_value = 1.0
        L(alb.outputs[2], col.inputs[6])
        L(light.outputs[0], col.inputs[7])
        emit = nt.nodes.new("ShaderNodeEmission")
        L(col.outputs[2], emit.inputs["Color"])
        alpha = math_node("ROUND", t.outputs["Alpha"]) if cut else None
        if mode in ("foliage_imp", "standard_cull"):
            front = math_node("SUBTRACT", 1.0, geo.outputs["Backfacing"])
            alpha = math_node("MULTIPLY", alpha, front) if alpha is not None else front
        out_node = next(n for n in nt.nodes if n.type == "OUTPUT_MATERIAL")
        if alpha is None:
            L(emit.outputs[0], out_node.inputs["Surface"])
        else:
            hole = nt.nodes.new("ShaderNodeBsdfTransparent")
            mix = nt.nodes.new("ShaderNodeMixShader")
            L(alpha, mix.inputs[0])
            L(hole.outputs[0], mix.inputs[1])
            L(emit.outputs[0], mix.inputs[2])
            L(mix.outputs[0], out_node.inputs["Surface"])
        return m

    def facing_copy(ob, eye):
        """A copy of impostor `ob` with only the faces that face `eye`, as the game draws it (back faces culled).
        Cycles cannot cull: with both coincident faces of a double-faced quad there, it hits the back one and skips
        the front one, and the sky shows through (build_tree_kit.front_faces_only)."""
        import bmesh
        me = ob.data.copy()
        bm = bmesh.new()
        bm.from_mesh(me)
        mw = ob.matrix_world
        gone = [f for f in bm.faces
                if (mw.to_3x3() @ f.normal).dot(eye - mw @ f.calc_center_median()) <= 0.0]
        bmesh.ops.delete(bm, geom=gone, context="FACES_ONLY")
        bm.to_mesh(me)
        bm.free()
        copy = ob.copy()
        copy.data = me
        copy.name = "STRIP_" + ob.name
        bpy.context.scene.collection.objects.link(copy)
        return copy

    for kit, k in kits(before):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        sc = bpy.context.scene
        sc.render.engine = "CYCLES"
        sc.cycles.device = "CPU"
        sc.cycles.samples = 24
        sc.cycles.use_denoising = False
        sc.cycles.max_bounces = 0
        sc.cycles.transparent_max_bounces = 96
        sc.view_settings.view_transform = "Standard"
        sc.render.film_transparent = True            # composed over the sky in compose(), which also measures it
        sc.render.image_settings.file_format = "PNG"
        sc.render.image_settings.color_mode = "RGBA"
        w = bpy.data.worlds.new("Sky")
        w.use_nodes = True
        bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
        bg.inputs["Color"].default_value = (0.42, 0.55, 0.72, 1.0)
        bg.inputs["Strength"].default_value = 1.0
        sc.world = w
        cam = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
        sc.collection.objects.link(cam)
        sc.camera = cam
        cam.data.sensor_fit = "VERTICAL"
        cam.data.clip_end = 1000
        species = json.load(open(k["species"], encoding="utf-8"))
        lod = species["lod"]
        bpy.ops.import_scene.gltf(filepath=k["glb"])
        tex = k["tex"]
        normals = os.path.join(tex, "tree_impostors_normal.png")
        has_n = kit == "after" and os.path.exists(normals)
        mats = dict(
            bark=material("bark", os.path.join(tex, "tree_atlas.png"), "standard", cut=False),
            leaves=material("leaves", os.path.join(tex, "tree_leaves.png"), "foliage"),
            lod1_old=material("lod1_old", os.path.join(tex, "tree_atlas.png"), "standard"),
            imp=(material("imp", os.path.join(tex, "tree_impostors.png"), "foliage_imp", normals) if has_n else
                 material("imp_old", os.path.join(tex, "tree_impostors.png"), "standard_cull")))
        objs = {o.name: o for o in sc.objects if o.type == "MESH"}
        for o in objs.values():
            o.hide_render = True
            o.rotation_euler = (0.0, 0.0, YAW)
        bpy.context.view_layer.update()
        for r, (vid, side) in enumerate(ROWS):
            v = next(x for x in species["variants"] if x["id"] == vid)
            e = (lod["shrub_lod0_end_m"], lod["shrub_lod1_end_m"]) if v["shrub"] else (lod["lod0_end_m"],
                                                                                         lod["lod1_end_m"])
            parts = {
                "LOD0": [(vid + "_LOD0", "bark"), (vid + "_LEAVES", "leaves")],
                "LOD1": ([(vid + "_LOD1", "bark"), (vid + "_LOD1_LEAVES", "leaves")] if vid + "_LOD1_LEAVES" in objs
                         else [(vid + "_LOD1", "lod1_old")]),
                "IMP": [(vid + "_IMP", "imp")],
            }
            for p, (what, switch) in enumerate(PANELS):
                d = e[switch]
                y = -d if side == "south" else d
                for o in objs.values():
                    o.hide_render = True
                for o in [o for o in sc.objects if o.name.startswith("STRIP_")]:
                    bpy.data.objects.remove(o)
                for name, m in parts[what]:
                    o = objs.get(name)
                    if o is None:
                        continue
                    if what == "IMP":
                        o = facing_copy(o, Vector((0.0, y, 1.7)))
                    o.hide_render = False
                    o.data.materials.clear()
                    o.data.materials.append(mats[m])
                top, half = v["height"] + 0.6, v["impostor_size"] * 0.5 + 0.6
                lo, hi = math.atan2(-0.4 - 1.7, d), math.atan2(top - 1.7, d)
                pitch = (lo + hi) * 0.5
                fov_v = (hi - lo) * 1.04
                fov_h = 2 * math.atan2(half, d)
                cam.location = (0.0, y, 1.7)
                cam.rotation_euler = (math.pi / 2 + pitch, 0.0, 0.0 if side == "south" else math.pi)
                cam.data.angle = fov_v
                sc.render.resolution_y = max(16, int(round(2 * math.tan(fov_v / 2) * PX_PER_TAN)))
                sc.render.resolution_x = max(16, int(round(2 * math.tan(fov_h / 2) * PX_PER_TAN)))
                sc.render.filepath = os.path.join(out, f"{kit}_{r}_{p}.png")
                bpy.ops.render.render(write_still=True)
                print("panel", kit, vid, side, what, f"{d:.0f} m", sc.render.filepath, flush=True)
        with open(os.path.join(out, f"{kit}.json"), "w", encoding="utf-8") as f:
            json.dump(dict(lod=lod), f)


# ------------------------------------------------------------------ Python (PIL): the strip
def compose(panels, out):
    from PIL import Image, ImageDraw, ImageFont

    def font(size):
        for name in ("arialbd.ttf", "arial.ttf", "DejaVuSans.ttf"):
            try:
                return ImageFont.truetype(name, size)
            except OSError:
                continue
        return ImageFont.load_default()

    import numpy as np

    big, small, tiny = font(30), font(22), font(19)
    lods = {kit: json.load(open(os.path.join(panels, f"{kit}.json")))["lod"] for kit in ("before", "after")}
    gap, pair_gap, kit_gap, label_w, head, foot = 6, 26, 70, 230, 120, 70
    sky = np.array([1.055 * c ** (1 / 2.4) - 0.055 for c in (0.42, 0.55, 0.72)])     # the world colour, sRGB

    def measure(rgba):
        """The tree's mean colour (alpha-weighted, sRGB), its value (luma) and its cover (summed alpha)."""
        a = rgba[..., 3:4]
        mean = (rgba[..., :3] * a).sum((0, 1)) / max(float(a.sum()), 1e-6)
        return mean, float(mean @ np.array([0.2126, 0.7152, 0.0722])), float(a.sum())

    rows, stats = [], {}
    for r, (vid, side) in enumerate(ROWS):
        ims = {}
        for kit in ("before", "after"):
            for p in range(len(PANELS)):
                px = np.asarray(Image.open(os.path.join(panels, f"{kit}_{r}_{p}.png")).convert("RGBA"), float) / 255
                stats[(r, kit, p)] = measure(px)
                rgb = px[..., :3] * px[..., 3:4] + sky * (1 - px[..., 3:4])
                ims[(kit, p)] = Image.fromarray((rgb * 255 + 0.5).astype(np.uint8))
        rows.append((vid, side, ims))
    print("pair                         value (luma)    cover   (the second panel against the first)")
    for r, (vid, side) in enumerate(ROWS):
        for kit in ("before", "after"):
            for a, b in ((0, 1), (2, 3)):
                (_, va, ca), (_, vb, cb) = stats[(r, kit, a)], stats[(r, kit, b)]
                print(f"{vid:9s} {side:5s} {kit:6s} {PANELS[a][0]}>{PANELS[b][0]}  {va:.3f} -> {vb:.3f} "
                      f"({vb / va:.2f})  {cb / max(ca, 1e-6):.2f}")
    col_w = {(kit, p): max(210, max(rows[i][2][(kit, p)].width for i in range(len(rows))))
             for kit in ("before", "after") for p in range(len(PANELS))}
    width = label_w
    for kit in ("before", "after"):
        for p in range(len(PANELS)):
            width += col_w[(kit, p)] + (pair_gap if p == 1 else gap)
        width += kit_gap
    heights = [max(im.height for im in ims.values()) + foot for _, _, ims in rows]
    sheet = Image.new("RGB", (width, head + sum(heights) + 20), (24, 26, 30))
    dr = ImageDraw.Draw(sheet)
    x = label_w
    xs = {}
    for kit in ("before", "after"):
        start = x
        for p in range(len(PANELS)):
            xs[(kit, p)] = x
            x += col_w[(kit, p)] + (pair_gap if p == 1 else gap)
        lod = lods[kit]
        title = "BEFORE (the kit the user tested)" if kit == "before" else "AFTER (matched LODs)"
        dr.text((start, 14), title, fill=(240, 240, 240), font=big)
        dr.text((start, 54), f"trees switch at {lod['lod0_end_m']:.0f} m and {lod['lod1_end_m']:.0f} m "
                f"(shrubs {lod['shrub_lod0_end_m']:.0f} / {lod['shrub_lod1_end_m']:.0f} m)", fill=(190, 190, 190),
                font=small)
        x += kit_gap
    y = head
    for r, ((vid, side, ims), h) in enumerate(zip(rows, heights)):
        dr.text((16, y + h // 2 - 30), vid, fill=(240, 240, 240), font=big)
        dr.text((16, y + h // 2 + 8), "sun behind you" if side == "south" else "against the sun", fill=(180, 180, 180),
                font=small)
        for (kit, p), im in ims.items():
            what, switch = PANELS[p]
            px = xs[(kit, p)] + (col_w[(kit, p)] - im.width) // 2
            sheet.paste(im, (px, y + h - foot - im.height))
            lod = lods[kit]
            shrub = vid in ("hawthorn", "hazel")
            d = (lod["shrub_lod0_end_m"], lod["shrub_lod1_end_m"])[switch] if shrub else \
                (lod["lod0_end_m"], lod["lod1_end_m"])[switch]
            dr.text((px, y + h - foot + 6), f"{what} @ {d:.0f} m", fill=(200, 200, 200), font=small)
            if p % 2 == 1:
                (_, va, ca), (_, vb, cb) = stats[(r, kit, p - 1)], stats[(r, kit, p)]
                bad = abs(vb / va - 1) > 0.06 or abs(cb / max(ca, 1e-6) - 1) > 0.08
                dr.text((px, y + h - foot + 34), f"value {vb / va:.2f}  cover {cb / max(ca, 1e-6):.2f}",
                        fill=(240, 150, 120) if bad else (150, 220, 150), font=tiny)
        y += h
    sheet.save(out, quality=80, optimize=True)
    print("strip", out, sheet.size)


if __name__ == "__main__":
    if "--compose" in sys.argv:
        i = sys.argv.index("--compose")
        compose(sys.argv[i + 1], sys.argv[i + 2])
    else:
        args = sys.argv[sys.argv.index("--") + 1:]
        render(args[0], args[1])
