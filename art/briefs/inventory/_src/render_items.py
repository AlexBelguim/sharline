"""Render the inventory mockups' item pictures from the game's own models: guns assembled from their base GLB and
parts on the named sockets (weapon_models.ron), single parts, a few container props, and the R6 / C3 frames.

  blender -b --factory-startup -P render_items.py -- <game_assets_dir> <out_dir> [only,names]

Everything renders on a transparent background with a soft key light and a teal rim (the B Night hangar look).
Grid icons are orthographic side views of the shooter's RIGHT side (-X), so the muzzle points right; the gun edit
hero is a three-quarter view. The weapon GLBs are Git LFS files: run `git lfs checkout game/assets/models/weapons
game/assets/props/containers` first if they are pointers.
"""
import math
import os
import sys

import bpy
from mathutils import Matrix, Vector

argv = sys.argv[sys.argv.index("--") + 1:]
ASSETS, OUT = argv[0], argv[1]
ONLY = set(argv[2].split(",")) if len(argv) > 2 and argv[2] else None
os.makedirs(OUT, exist_ok=True)
W = "models/weapons/"

# gun prefix and base file, as weapon_models.ron has them
GUNS = {
    "mako": ("MAKO", W + "mako/mako_base.glb"),
    "warden": ("WARDEN", W + "warden/warden_base.glb"),
    "hornet": ("HORNET", W + "hornet/hornet_base.glb"),
    "heron": ("HERON", W + "heron/heron_base.glb"),
    "bison": ("BISON", W + "bison/bison_base.glb"),
    "mastiff": ("MASTIFF", W + "mastiff/mastiff_base.glb"),
    "wren": ("WREN", W + "wren/wren_base.glb"),
}
# part id -> (file, socket), from weapon_models.ron
PARTS = {
    "optic_reddot": (W + "optics/ATT_optic_reddot.glb", "Optic"),
    "optic_holo": (W + "optics/ATT_optic_holo.glb", "Optic"),
    "optic_projector": (W + "optics/ATT_optic_projector.glb", "Optic"),
    "optic_3x": (W + "optics/ATT_optic_3x.glb", "Optic"),
    "optic_sniper": (W + "optics/ATT_optic_sniper.glb", "Optic"),
    "optic_thermal": (W + "optics/ATT_optic_thermal.glb", "Optic"),
    "optic_4x": (W + "optics/ATT_optic_4x.glb", "Optic"),
    "optic_pistol_dot": (W + "optics/ATT_optic_pistol_dot.glb", "Optic"),
    "mako_stock_standard": (W + "mako/MAKO_stock_standard.glb", "Stock"),
    "mako_stock_light": (W + "mako/MAKO_stock_light.glb", "Stock"),
    "mako_stock_precision": (W + "mako/MAKO_stock_precision.glb", "Stock"),
    "warden_stock_standard": (W + "warden/warden_stock_standard.glb", "Stock"),
    "stock_tube_t1": (W + "stocks/ATT_stock_tube_t1.glb", "Stock"),
    "stock_tube_t2": (W + "stocks/ATT_stock_tube_t2.glb", "Stock"),
    "stock_tube_t3": (W + "stocks/ATT_stock_tube_t3.glb", "Stock"),
    "heron_stock_std": (W + "heron/HERON_stock_std.glb", "Stock"),
    "mag_30": (W + "mako/MAKO_mag_30.glb", "Mag"),
    "mag_45": (W + "mako/MAKO_mag_45.glb", "Mag"),
    "mag_drum60": (W + "mako/MAKO_mag_drum60.glb", "Mag"),
    "mag_5": (W + "warden/warden_mag_5.glb", "Mag"),
    "hornet_mag_30": (W + "hornet/HORNET_mag_30.glb", "Mag"),
    "heron_mag_10": (W + "heron/HERON_mag_10.glb", "Mag"),
    "bison_tube_6": (W + "bison/BISON_tube_6.glb", "Mag"),
    "mastiff_mag_7": (W + "mastiff/MASTIFF_mag_7.glb", "Mag"),
    "wren_mag_20": (W + "wren/WREN_mag_20.glb", "Mag"),
    "grip_t1": (W + "tactical/ATT_grip_t1.glb", "Under"),
    "grip_t2": (W + "tactical/ATT_grip_t2.glb", "Under"),
    "grip_t3": (W + "tactical/ATT_grip_t3.glb", "Under"),
    "ugl_launcher": (W + "tactical/ATT_ugl_launcher.glb", "Under"),
    "laser": (W + "tactical/ATT_laser_R.glb", "Side_R"),
    "flashlight": (W + "tactical/ATT_flashlight_R.glb", "Side_R"),
    "supp_556": (W + "muzzle/ATT_supp_556.glb", "Muzzle"),
    "supp_9mm": (W + "muzzle/ATT_supp_9mm.glb", "Muzzle"),
    "comp_556_t1": (W + "muzzle/ATT_comp_556_t1.glb", "Muzzle"),
    "comp_556_t2": (W + "muzzle/ATT_comp_556_t2.glb", "Muzzle"),
    "comp_556_t3": (W + "muzzle/ATT_comp_556_t3.glb", "Muzzle"),
    "comp_9mm_t2": (W + "muzzle/ATT_comp_9mm_t2.glb", "Muzzle"),
    "choke_wide": (W + "muzzle/ATT_choke_wide.glb", "Muzzle"),
    "heron_stock_cheek": (W + "heron/HERON_stock_cheek.glb", "Stock"),
    "heron_mag_20": (W + "heron/HERON_mag_20.glb", "Mag"),
    "hornet_mag_45": (W + "hornet/HORNET_mag_45.glb", "Mag"),
    "bison_tube_8": (W + "bison/BISON_tube_8.glb", "Mag"),
}

# name -> (gun, [parts], view, width_px)
GUN_JOBS = {
    "gun_mako": ("mako", ["optic_holo", "mako_stock_standard", "mag_30"], "side", 1100),
    "gun_mako_cqb": ("mako", ["optic_holo", "stock_tube_t2", "mag_30", "grip_t2", "laser", "comp_556_t2"], "side", 1100),
    "gun_mako_cqb_hero": ("mako", ["optic_holo", "stock_tube_t2", "mag_30", "grip_t2", "laser", "comp_556_t2"], "hero", 1500),
    "gun_mako_bare_hero": ("mako", [], "hero", 1500),
    "gun_mako_long": ("mako", ["optic_3x", "stock_tube_t3", "mag_45", "grip_t3", "supp_556"], "side", 1100),
    "gun_warden": ("warden", ["optic_sniper", "warden_stock_standard", "mag_5"], "side", 1200),
    "gun_hornet": ("hornet", ["optic_reddot", "stock_tube_t1", "hornet_mag_30"], "side", 900),
    "gun_heron": ("heron", ["optic_4x", "heron_stock_std", "heron_mag_10"], "side", 1100),
    "gun_bison": ("bison", ["optic_reddot", "stock_tube_t2", "bison_tube_6"], "side", 1100),
    "gun_mastiff": ("mastiff", ["mastiff_mag_7"], "side", 600),
    "gun_wren": ("wren", ["wren_mag_20", "optic_pistol_dot"], "side", 600),
    # the PRESETS mockup's builds
    "gun_mako_quiet": ("mako", ["optic_reddot", "mako_stock_light", "mag_30", "grip_t1", "laser", "supp_556"], "side", 1100),
    "gun_heron_dmr": ("heron", ["optic_4x", "heron_stock_cheek", "heron_mag_20", "grip_t2", "supp_556"], "side", 1100),
    "gun_hornet_rush": ("hornet", ["optic_reddot", "stock_tube_t1", "hornet_mag_45", "grip_t1", "laser", "comp_9mm_t2"], "side", 900),
    "gun_bison_door": ("bison", ["optic_reddot", "stock_tube_t2", "bison_tube_8", "choke_wide"], "side", 1100),
}
PART_JOBS = [p for p in PARTS if p not in ("mako_stock_standard", "warden_stock_standard", "heron_stock_std",
                                           "heron_mag_10", "bison_tube_6", "bison_tube_8")]
PROP_JOBS = {
    "prop_backpack": "props/containers/backpack/backpack.glb",
    "prop_duffel": "props/containers/duffel_bag/duffel_bag.glb",
    "prop_weapon_case": "props/containers/weapon_case/weapon_case.glb",
    "prop_tool_chest": "props/containers/tool_chest/tool_chest.glb",
    "prop_ammo_box": "props/containers/ammo_box/ammo_box.glb",
    "knife": W + "knife/knife_throw.glb",
}
FRAME_JOBS = {"frame_r6": "characters/r6/r6.glb", "frame_c3": "characters/c3/c3.glb", "frame_rain": "characters/rain/rain.glb", "frame_sc2": "characters/sc2/sc2.glb",
              "frame_a1": "characters/a1/a1.glb"}


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    for eng in ("BLENDER_EEVEE_NEXT", "BLENDER_EEVEE"):
        try:
            sc.render.engine = eng
            break
        except TypeError:
            pass
    sc.render.film_transparent = True
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    try:
        sc.view_settings.view_transform = "AgX"
    except TypeError:
        sc.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("w")
    sc.world = world
    world.use_nodes = True
    bg = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs[0].default_value = (0.32, 0.35, 0.4, 1)
    bg.inputs[1].default_value = 0.55
    return sc


def import_glb(rel):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(ASSETS, rel))
    return [o for o in bpy.data.objects if o not in before]


def attach(base_objs, prefix, part):
    file, socket = PARTS[part]
    sock = next((o for o in base_objs if o.name.startswith(f"{prefix}_SOCKET_{socket}")), None)
    new = import_glb(file)
    if sock is None:
        print("no socket", prefix, socket)
        return new
    for o in new:
        if o.parent is None:
            mb = o.matrix_basis.copy()
            o.parent = sock
            o.matrix_parent_inverse = Matrix.Identity(4)
            o.matrix_basis = mb
    return new


def meshes(objs):
    return [o for o in objs if o.type == "MESH" and not o.hide_render]


def bounds(obs):
    lo = Vector((1e9, 1e9, 1e9))
    hi = Vector((-1e9, -1e9, -1e9))
    dg = bpy.context.evaluated_depsgraph_get()
    for o in obs:
        ev = o.evaluated_get(dg)
        me = ev.to_mesh()
        for v in me.vertices:
            w = ev.matrix_world @ v.co
            lo = Vector(map(min, lo, w))
            hi = Vector(map(max, hi, w))
        ev.to_mesh_clear()
    return lo, hi


def light(sc, name, kind, energy, color, loc, target, size=1.0):
    ld = bpy.data.lights.new(name, kind)
    ld.energy = energy
    ld.color = color
    if hasattr(ld, "size"):
        ld.size = size
    ob = bpy.data.objects.new(name, ld)
    sc.collection.objects.link(ob)
    ob.location = loc
    ob.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()


def lights(sc, c, r):
    # r: the subject's size, so small parts and whole robots get the same look
    light(sc, "key", "AREA", 260 * r * r, (1.0, 0.95, 0.88), c + Vector((-1.6, -1.2, 1.6)) * r, c, 1.6 * r)
    light(sc, "fill", "AREA", 90 * r * r, (0.85, 0.9, 1.0), c + Vector((-1.4, 1.6, 0.4)) * r, c, 2.0 * r)
    light(sc, "rim", "AREA", 300 * r * r, (0.35, 0.95, 0.9), c + Vector((1.4, 0.4, 1.4)) * r, c, 1.2 * r)
    light(sc, "top", "AREA", 120 * r * r, (1.0, 1.0, 1.0), c + Vector((0, 0, 2.2)) * r, c, 2.0 * r)


def camera(sc):
    cd = bpy.data.cameras.new("cam")
    cam = bpy.data.objects.new("cam", cd)
    sc.collection.objects.link(cam)
    sc.camera = cam
    return cam, cd


def render(sc, path):
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    print("wrote", path)


def shoot_side(sc, objs, path, width):
    """Orthographic, from the shooter's right (-X): the long axis (Y) across, Z up; muzzle (-Y) on the right."""
    lo, hi = bounds(meshes(objs))
    c = (lo + hi) / 2
    span_y, span_z = hi.y - lo.y, hi.z - lo.z
    pad = 1.06
    sc.render.resolution_x = width
    sc.render.resolution_y = max(64, int(width * span_z / max(span_y, 1e-4)))
    cam, cd = camera(sc)
    cd.type = "ORTHO"
    cd.ortho_scale = max(span_y, span_z) * pad
    if span_z > span_y:
        sc.render.resolution_x = max(64, int(sc.render.resolution_y * span_y / span_z))
    d = max(span_y, span_z) * 3
    cam.location = c + Vector((-d, 0, 0))
    cam.rotation_euler = (c - cam.location).to_track_quat("-Z", "Y").to_euler()
    lights(sc, c, max(span_y, span_z, 0.05))
    render(sc, path)


def shoot_persp(sc, objs, path, w, h, yaw_deg, pitch_deg, lens, fill=0.82, target=None):
    """Perspective from the subject's front-right: yaw 0 looks from -X (the right side), positive turns toward the
    front (-Y)."""
    lo, hi = bounds(meshes(objs))
    c = (lo + hi) / 2 if target is None else target
    size = (hi - lo).length
    sc.render.resolution_x, sc.render.resolution_y = w, h
    cam, cd = camera(sc)
    cd.lens = lens
    yaw, pitch = math.radians(yaw_deg), math.radians(pitch_deg)
    dirv = Vector((-math.cos(yaw) * math.cos(pitch), -math.sin(yaw) * math.cos(pitch), math.sin(pitch)))
    # distance so the subject fills about `fill` of the frame's width
    fov = 2 * math.atan(36 / (2 * lens))
    dist = (size / fill) / (2 * math.tan(fov / 2)) * 0.95
    cam.location = c + dirv * dist
    cam.rotation_euler = (c - cam.location).to_track_quat("-Z", "Y").to_euler()
    lights(sc, c, size * 0.8)
    render(sc, path)


def want(name):
    return ONLY is None or name in ONLY


for name, (gun, parts, view, width) in GUN_JOBS.items():
    if not want(name):
        continue
    sc = reset()
    prefix, base = GUNS[gun]
    objs = import_glb(base)
    for p in parts:
        objs += attach(objs, prefix, p)
    bpy.context.view_layer.update()
    path = os.path.join(OUT, f"{name}.png")
    if view == "side":
        shoot_side(sc, objs, path, width)
    else:
        # three-quarter from the shooter's right and a little in front, slightly above: muzzle toward the right
        shoot_persp(sc, objs, path, width, int(width * 0.5), 18, 10, 85, fill=0.9)

for part in PART_JOBS:
    name = f"part_{part}"
    if not want(name):
        continue
    sc = reset()
    objs = import_glb(PARTS[part][0])
    bpy.context.view_layer.update()
    shoot_persp(sc, objs, os.path.join(OUT, f"{name}.png"), 512, 512, -35, 22, 85, fill=0.7)

for name, rel in PROP_JOBS.items():
    if not want(name):
        continue
    sc = reset()
    objs = import_glb(rel)
    bpy.context.view_layer.update()
    if name == "knife":
        shoot_side(sc, objs, os.path.join(OUT, f"{name}.png"), 700)
    else:
        shoot_persp(sc, objs, os.path.join(OUT, f"{name}.png"), 512, 512, -55, 24, 70, fill=0.72)

for name, rel in FRAME_JOBS.items():
    if not want(name):
        continue
    sc = reset()
    objs = import_glb(rel)
    arms = [o for o in objs if o.type == "ARMATURE"]
    idle = next((a for a in bpy.data.actions if a.name.lower().startswith("idle")), None)
    if idle and arms:
        arm = arms[0]
        if arm.animation_data is None:
            arm.animation_data_create()
        arm.animation_data.action = idle
        try:
            if hasattr(idle, "slots") and len(idle.slots):
                arm.animation_data.action_slot = idle.slots[0]
        except Exception as e:  # noqa: BLE001
            print("slot:", e)
        sc.frame_set(int(idle.frame_range[0]) + 10)
    bpy.context.view_layer.update()
    ms = [o for o in objs if o.type == "MESH"]
    keep = [o for o in ms if o.name.upper().endswith("LOD0")] or [o for o in ms if o.parent is not None]
    for o in ms:
        if o not in keep:
            o.hide_render = True
    lo, hi = bounds(keep)
    h = hi.z - lo.z
    tgt = Vector(((lo.x + hi.x) / 2, (lo.y + hi.y) / 2, lo.z + h * 0.5))
    # front three-quarter: yaw 90 looks from the front (-Y); a little toward the model's right
    shoot_persp(sc, keep, os.path.join(OUT, f"{name}.png"), 900, 1400, 68, 4, 50, fill=0.95, target=tgt)
