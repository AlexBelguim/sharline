"""Overview renders of the furniture sets for art/props_audit/sets/ (EEVEE, from the exported glbs).

  blender -b --factory-startup -P assets/props/furniture_sets/render_sets.py -- [--only lineup_A,kitchen_B,...] [--res 1600]

Shots: lineup_<set> (every piece of a set in rows, labelled), kitchen_<set> (an L kitchen run assembled in a room
corner, wall units hung at 1.45 m), bedroom_<set> (a bedroom assembled), bathroom (the shared pieces), lights_lit (every
fixture in a dark room, lit only by its own KHR punctual light and emissive parts). Writes PNGs to the scratch folder
given by --out (default art/props_audit/sets/_raw); make_set_sheets.py turns them into the labelled JPEG sheets.
"""
import json
import math
import sys
from pathlib import Path

import bpy
from mathutils import Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
ARGV = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []


def arg(name, default=None):
    return ARGV[ARGV.index(name) + 1] if name in ARGV else default


OUT = Path(arg("--out", str(ROOT / "art/props_audit/sets/_raw")))
RES = int(arg("--res", "1600"))
# the staged game copies (deploy_props.py), so props from other builders render as the game sees them
ASSETS = ROOT / "game/assets"
CAT = {r["id"]: r for r in json.loads((ASSETS / "props/catalog.json").read_text())["props"]}
SUF = {"A": "", "B": "_oak", "C": "_slate"}


# ============================================================================================== scene
def reset(world=(.62, .66, .72), strength=.9, sun=3.0):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    for eng in ("BLENDER_EEVEE", "BLENDER_EEVEE_NEXT"):
        try:
            sc.render.engine = eng
            break
        except TypeError:
            pass
    sc.view_settings.view_transform = "AgX"
    try:
        sc.view_settings.look = "AgX - Medium High Contrast"
    except TypeError:
        pass
    w = bpy.data.worlds.new("w")
    sc.world = w
    w.use_nodes = True
    bg = w.node_tree.nodes["Background"]
    bg.inputs[0].default_value = (*world, 1)
    bg.inputs[1].default_value = strength
    if sun:
        d = bpy.data.lights.new("Sun", "SUN")
        d.energy = sun
        d.angle = math.radians(6)
        d.color = (1, .93, .84)
        o = bpy.data.objects.new("Sun", d)
        sc.collection.objects.link(o)
        o.rotation_euler = (math.radians(48), math.radians(8), math.radians(-38))
    try:
        sc.eevee.use_shadows = True
        sc.eevee.use_raytracing = True
    except AttributeError:
        pass
    return sc


def flat_mat(name, rgb, rough=.8):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    p = m.node_tree.nodes["Principled BSDF"]
    p.inputs["Base Color"].default_value = (*rgb, 1)
    p.inputs["Roughness"].default_value = rough
    return m


def plane(name, size, loc, rot=(0, 0, 0), mat=None):
    bpy.ops.mesh.primitive_plane_add(size=1, location=loc, rotation=rot)
    ob = bpy.context.active_object
    ob.name = name
    ob.scale = (size[0], size[1], 1)
    if mat:
        ob.data.materials.append(mat)
    return ob


def box(name, lo, hi, mat):
    lo, hi = Vector(lo), Vector(hi)
    bpy.ops.mesh.primitive_cube_add(size=1, location=(lo + hi) / 2)
    ob = bpy.context.active_object
    ob.name = name
    ob.scale = hi - lo
    ob.data.materials.append(mat)
    return ob


def place(pid, loc, yaw=0.0, tilt=None, light_scale=1.0):
    """Import a catalog prop's glb and put its root at loc, turned by yaw (degrees, about Z) and tilt (x, y deg)."""
    r = CAT[pid]
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(ASSETS / r["glb"]))
    new = [o for o in bpy.data.objects if o not in before]
    roots = [o for o in new if o.parent is None]
    holder = bpy.data.objects.new("HOLD_" + pid, None)
    bpy.context.scene.collection.objects.link(holder)
    for o in roots:
        o.parent = holder
    holder.location = loc
    holder.rotation_mode = "ZYX"
    tx, ty = tilt or (0, 0)
    holder.rotation_euler = (math.radians(tx), math.radians(ty), math.radians(yaw))
    for o in new:
        if o.type == "LIGHT":
            o.data.energy *= light_scale
            o.data.use_shadow = False           # as in the game: the fixtures' lights cast no shadows
    return holder


def label(text, loc, size=.09, yaw=0.0):
    bpy.ops.object.text_add(location=loc, rotation=(0, 0, math.radians(yaw)))
    t = bpy.context.active_object
    t.data.body = text
    t.data.size = size
    t.data.align_x = "CENTER"
    t.data.materials.append(LABEL_MAT)
    return t


def camera(eye, target, lens=35, ortho=None):
    cam = bpy.data.objects.new("Cam", bpy.data.cameras.new("Cam"))
    bpy.context.scene.collection.objects.link(cam)
    bpy.context.scene.camera = cam
    cam.location = eye
    cam.rotation_euler = (Vector(target) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
    cam.data.lens = lens
    cam.data.clip_end = 200
    if ortho:
        cam.data.type = "ORTHO"
        cam.data.ortho_scale = ortho
    return cam


def render(name, w=None, h=None):
    sc = bpy.context.scene
    sc.render.resolution_x = w or RES
    sc.render.resolution_y = h or int(RES * 9 / 16)
    sc.render.filepath = str(OUT / (name + ".png"))
    OUT.mkdir(parents=True, exist_ok=True)
    bpy.ops.render.render(write_still=True)
    print("RENDERED", name, flush=True)


# ============================================================================================== shots
def size_of(pid):
    s = CAT[pid].get("size_m", [1, 1, 1])
    return s[0], s[1], s[2]


def row(ids, y, x0=0.0, gap=.35, yaws=None, label_y=None, tilts=None, zs=None):
    x = x0
    for k, pid in enumerate(ids):
        w = size_of(pid)[0] if not yaws or yaws[k] in (0, 180) else size_of(pid)[1]
        cx = x + w / 2
        place(pid, (cx, y, zs[k] if zs else 0), yaws[k] if yaws else 0, tilts[k] if tilts else None, .25)
        ly = (label_y if label_y is not None else y - .75) - (.28 if k % 2 else 0)     # staggered, so narrow neighbours read
        label(pid, (cx, ly, .002), .15)
        x += w + gap
    return x


def floor_mat():
    return flat_mat("Floor", (.30, .29, .27), .9)


def lineup(s):
    """Every piece of a set in four labelled rows: floor units, tall and wall units, dining and living, bedroom."""
    reset()
    global LABEL_MAT
    LABEL_MAT = flat_mat("Label", (.02, .02, .02), .6)
    plane("Floor", (80, 80), (0, 0, 0), mat=flat_mat("Floor", (.42, .41, .39), .9))
    suf = SUF[s]
    k1 = [i + suf for i in ("kitchen_corner", "kitchen_sink", "kitchen_sink_single", "dishwasher", "kitchen_hob", "kitchen_drawer",
                            "kitchen_base", "kitchen_base_1door", "kitchen_base_narrow", "worktop_end")]
    k2 = [i + suf for i in ("kitchen_tall", "fridge_freezer", "kitchen_wall", "kitchen_wall_1door", "kitchen_wall_narrow",
                            "extractor_hood")] + ["floor_lamp" + suf, "table_lamp" + suf]
    tilts, zs = None, None
    if s == "A":
        living = ["dining_table", "dining_chair_sage", "dining_chair_sage", "rug", "sofa", "armchair", "media_unit"]
        tilts = [None, None, (-90, 0), None, None, None, None]
        zs = [0, 0, .27, 0, 0, 0, 0]
        bed = ["bed", "bed_single", "kids_bed", "wardrobe", "dresser", "nightstand", "bookcase"]
    elif s == "B":
        living = ["dining_table_oak", "rug_oak", "sofa_oak", "armchair_oak"]
        bed = ["bed_oak", "bed_single_oak", "bunk_bed_oak", "wardrobe_oak", "dresser_oak", "nightstand_oak"]
    else:
        living = ["dining_table_slate", "dining_chair_slate", "dining_chair_slate", "rug_slate", "sofa_slate", "armchair_slate",
                  "media_unit_slate"]
        tilts = [None, None, (-90, 0), None, None, None, None]
        zs = [0, 0, .24, 0, 0, 0, 0]
        bed = ["bed_slate", "bed_single_slate", "wardrobe_slate", "dresser_slate", "nightstand_slate"]
    widths = []
    # back to front, so the tall pieces hide nothing: tall and wall units, floor units, dining and living, bedroom
    rows = [(k2, 3.4, None, None, .55), (k1, .9, None, None, .55), (living, -1.9, tilts, zs, .45), (bed, -5.2, None, None, .45)]
    for ids, y, ti, z, gap in rows:
        widths.append(sum(size_of(i)[0] for i in ids) + gap * (len(ids) - 1))
    width = max(widths)
    for (ids, y, ti, z, gap), w in zip(rows, widths):
        row(ids, y, (width - w) / 2, gap, tilts=ti, zs=z, label_y=y - (1.35 if y < -4 else .8))
    camera((width / 2, -14.5, 9.0), (width / 2, -.6, .3), 30)
    render("lineup_" + s, RES, int(RES * .62))


def room(walls, size=(6, 6), wall_rgb=(.62, .6, .55), floor_rgb=(.32, .26, .2)):
    """A room corner: floor, back wall at y = walls[0], left (-X) wall at x = walls[1] or right (+X) at walls[2]."""
    wm = flat_mat("Wall", wall_rgb, .9)
    plane("Floor", (size[0] * 2, size[1] * 2), (0, 0, 0), mat=flat_mat("Floor", floor_rgb, .85))
    yb, xl, xr = walls
    box("Wall_Back", (-size[0], yb, 0), (size[0], yb + .12, 2.6), wm)
    if xl is not None:
        box("Wall_Left", (xl - .12, -size[1], 0), (xl, yb + .12, 2.6), wm)
    if xr is not None:
        box("Wall_Right", (xr, -size[1], 0), (xr + .12, yb + .12, 2.6), wm)


def kitchen(s):
    """An L kitchen in a back-right corner on the fitted-kitchen grid: along the back wall the corner unit, double sink,
    dishwasher, hob (hood above), narrow unit, drawers, fridge-freezer and tall larder with an end panel; down the right
    wall a 2-door unit and an end panel; wall units 0.54 m above the worktop, tops level with the tall unit."""
    reset(sun=2.2)
    global LABEL_MAT
    LABEL_MAT = flat_mat("Label", (.9, .9, .88), .6)
    suf = SUF[s]
    P = lambda i: i + suf  # noqa: E731
    yw = .30                                # back wall plane; floor units' pivot y = 0 (half their 0.6 m depth)
    xc = 1.35                               # corner unit pivot x; right wall at xc + .45
    xr = xc + .45
    room((yw, None, xr), floor_rgb=(.36, .30, .22) if s != "C" else (.22, .22, .23))
    x = xc - .45                            # left edge of the corner unit
    run = [("kitchen_sink", .9), ("dishwasher", .6), ("kitchen_hob", .6), ("kitchen_base_narrow", .3), ("kitchen_drawer", .6),
           ("fridge_freezer", .6), ("kitchen_tall", .6)]
    xs = {}
    for item, w in run:
        cx = x - w / 2
        xs[item] = cx
        place(P(item), (cx, 0, 0))
        x -= w
    place(P("worktop_end"), (x - .009, 0, 0))
    place(P("kitchen_corner"), (xc, 0, 0))
    # down the right wall (units face -X: yaw -90, their back on the right wall), starting 0.9 m out from the back wall
    y = yw - .9
    place(P("kitchen_base"), (xr - .30, y - .45, 0), -90)
    place(P("worktop_end"), (xr - .30, y - .9 - .009, 0), -90)
    # wall units at 1.45 m (back face on the wall), the hood over the hob with its canopy at 1.55 m
    place(P("kitchen_wall_1door"), (xs["dishwasher"], yw, 1.45))
    place(P("extractor_hood"), (xs["kitchen_hob"], yw, 1.55))
    place(P("kitchen_wall_narrow"), (xs["kitchen_base_narrow"], yw, 1.45))
    place(P("kitchen_wall_1door"), (xs["kitchen_drawer"], yw, 1.45))
    place(P("kitchen_wall"), (xr, y - .45, 1.45), -90)
    place("pendant_cage" if s == "C" else P("pendant_dome"), (-.4, -1.7, 2.6), 0, None, 1.0)
    camera((-3.2, -5.0, 1.75), (-.2, .0, 1.0), 24)
    render("kitchen_" + s)


def bedroom(s):
    reset(sun=1.6)
    global LABEL_MAT
    LABEL_MAT = flat_mat("Label", (.9, .9, .88), .6)
    suf = SUF[s]
    yb = 1.1
    room((yb, -2.4, None), floor_rgb=(.36, .28, .2) if s != "C" else (.25, .24, .23))
    bed = {"A": "bed", "B": "bed_oak", "C": "bed_slate"}[s]
    W = size_of(bed)[0]
    bl = size_of(bed)[1]
    place(bed, (0, yb - bl / 2 - .01 + .02, 0))
    ns = {"A": "nightstand", "B": "nightstand_oak", "C": "nightstand_slate"}[s]
    nw, nd, nh = size_of(ns)
    for sx in (-1, 1):
        x = sx * (W / 2 + nw / 2 + .08)
        place(ns, (x, yb - .25, 0))
        place("table_lamp" + suf, (x + .05 * sx, yb - .17, CAT[ns]["size_m"][2] - (.1 if s == "A" else .07)), 0, None, 1.0)
    wd = {"A": "wardrobe", "B": "wardrobe_oak", "C": "wardrobe_slate"}[s]
    place(wd, (-2.4 + .32, -1.0, 0), 90)            # back on the left wall, front facing +X
    dr = {"A": "dresser", "B": "dresser_oak", "C": "dresser_slate"}[s]
    place(dr, (2.0, yb - .27, 0))
    place({"A": "rug", "B": "rug_oak", "C": "rug_slate"}[s], (0, -1.6, 0), 90)
    place("floor_lamp" + suf, (-1.7, .6, 0), 0, None, 1.0)
    if s == "B":
        place("bunk_bed_oak", (2.6, -1.6, 0), 90)
    camera((1.2, -5.2, 1.7), (-.2, -.2, .8), 24)
    render("bedroom_" + s)


def living(s):
    reset(sun=2.0)
    global LABEL_MAT
    LABEL_MAT = flat_mat("Label", (.9, .9, .88), .6)
    suf = SUF[s]
    yb = 1.4
    room((yb, -3.0, None), floor_rgb=(.36, .28, .2) if s != "C" else (.24, .23, .22))
    sofa = {"A": "sofa", "B": "sofa_oak", "C": "sofa_slate"}[s]
    place({"A": "rug", "B": "rug_oak", "C": "rug_slate"}[s], (-.6, 0, 0))
    place(sofa, (-.6, yb - .55, 0))
    arm = {"A": "armchair", "B": "armchair_oak", "C": "armchair_slate"}[s]
    place(arm, (-2.3, -.1, 0), -60)
    media = {"A": "media_unit", "B": None, "C": "media_unit_slate"}[s]
    if media:
        place(media, (-.6, -1.7, 0), 180)
    place("floor_lamp" + suf, (.9, yb - .4, 0), 0, None, 1.0)
    table = {"A": "dining_table", "B": "dining_table_oak", "C": "dining_table_slate"}[s]
    place(table, (2.4, -.2, 0), 90)
    chair = {"A": "dining_chair_sage", "B": None, "C": "dining_chair_slate"}[s]
    if chair:
        for k, (dx, dy, yaw) in enumerate(((-.55, -.5, 90), (-.55, .35, 90), (.6, -.5, -90))):
            place(chair, (2.4 + dx, -.2 + dy, 0), yaw)
        place(chair, (2.95, .45, .25), -90, (-90, 0))      # one chair knocked over on its back
    place("pendant_dome" + suf if s != "C" else "pendant_cage", (2.4, -.2, 2.6), 0, None, 1.0)
    camera((.6, -6.0, 1.8), (.1, -.1, .7), 22)
    render("living_" + s)


def bathroom():
    reset(sun=1.8)
    global LABEL_MAT
    LABEL_MAT = flat_mat("Label", (.9, .9, .88), .6)
    room((.45, None, None), floor_rgb=(.5, .5, .48))
    place("bath", (-1.4, .45 - .41, 0))
    place("toilet", (.25, .45 - .37, 0))
    place("vanity_basin", (1.05, .45 - .25, 0))
    place("shower", (2.3, .45 - .47, 0))
    place("flush_light", (.6, -.8, 2.6), 0, None, 1.0)
    camera((.4, -4.4, 1.7), (.4, .1, .9), 26)
    render("bathroom")


def lights_lit():
    """Every fixture in a dark room, lit only by itself (lights x2 for the print): ceiling fixtures under a ceiling at
    2.6 m, wall fixtures on the back wall at their mount heights, lamps on the floor and on plinths in front."""
    reset(world=(.02, .022, .03), strength=.5, sun=0)
    global LABEL_MAT
    LABEL_MAT = flat_mat("Label", (.02, .02, .02), .6)
    room((.6, None, None), size=(14, 8), wall_rgb=(.55, .53, .5), floor_rgb=(.3, .28, .26))
    box("Ceiling", (-14, -8, 2.6), (14, .72, 2.72), flat_mat("Ceiling", (.6, .58, .55), .9))
    back = ["pendant_dome", "pendant_dome_oak", "pendant_dome_slate", "pendant_cage", "flush_light", "led_panel", "wall_sconce",
            "wall_sconce_oak", "wall_sconce_slate", "wall_lantern"]
    front = ["floor_lamp", "floor_lamp_oak", "floor_lamp_slate", "table_lamp", "table_lamp_oak", "table_lamp_slate", "desk_lamp"]
    for ids, y, gap in ((back, -.3, 1.25), (front, -2.6, 1.6)):
        ws = [max(.4, CAT[p]["size_m"][0]) for p in ids]
        x = -(sum(ws) + gap * (len(ids) - 1)) / 2
        for pid, w in zip(ids, ws):
            r = CAT[pid]
            cx = x + w / 2
            if r.get("mount") == "ceiling":
                place(pid, (cx, y, 2.6), 0, None, 2.0)
            elif r.get("mount") == "wall":
                place(pid, (cx, .6, r.get("mount_z_m", 1.6)), 0, None, 2.0)
            elif pid.startswith(("table_lamp", "desk_lamp")):
                box("Plinth_" + pid, (cx - .25, y - .25, 0), (cx + .25, y + .25, .7), flat_mat("Plinth", (.3, .26, .2), .7))
                place(pid, (cx, y, .7), 0, None, 2.0)
            else:
                place(pid, (cx, y, 0), 0, None, 2.0)
            label(pid, (cx, y - (.55 if y > -1 else .45), .002), .13)
            x += w + gap
    camera((0, -11.5, 2.3), (0, -.9, 1.15), 24)
    render("lights_lit", RES, int(RES * .5))


def thumbs():
    """One front three-quarter thumbnail of every furniture-set prop (raw/thumbs/<id>.png), for the labelled sheets."""
    ids = [r["id"] for r in CAT.values() if "furniture_sets" in r.get("source", "")]
    for pid in ids:
        reset(sun=2.6)
        plane("Floor", (40, 40), (0, 0, 0), mat=flat_mat("Floor", (.42, .41, .39), .9))
        r = CAT[pid]
        mount = r.get("mount")
        z = 2.6 if mount == "ceiling" else (r.get("mount_z_m", 0) if mount == "wall" else 0)
        if mount:
            box("Wall", (-3, .0, 0), (3, .1, 2.6), flat_mat("Wall", (.62, .6, .55), .9)) if mount == "wall" else                 box("Ceiling", (-3, -3, 2.6), (3, 3, 2.7), flat_mat("Ceiling", (.62, .6, .55), .9))
        place(pid, (0, 0, z), 0, None, .4)
        sx, sy, sz = r["size_m"]
        s_ = max(sx, sy, sz)
        zc = (z - sz / 2) if mount == "ceiling" else z + sz / 2
        c = Vector((0, -sy * .1, zc))
        d = Vector((-1.0, -1.6, .85)).normalized()
        camera(tuple(c + d * s_ * 2.3), tuple(c), 40)
        render("thumbs/" + pid, 560, 480)


SHOTS = {"lineup_A": lambda: lineup("A"), "lineup_B": lambda: lineup("B"), "lineup_C": lambda: lineup("C"),
         "kitchen_A": lambda: kitchen("A"), "kitchen_B": lambda: kitchen("B"), "kitchen_C": lambda: kitchen("C"),
         "bedroom_A": lambda: bedroom("A"), "bedroom_B": lambda: bedroom("B"), "bedroom_C": lambda: bedroom("C"),
         "living_A": lambda: living("A"), "living_B": lambda: living("B"), "living_C": lambda: living("C"),
         "bathroom": bathroom, "lights_lit": lights_lit, "thumbs": thumbs}
LABEL_MAT = None

if __name__ == "__main__":
    only = arg("--only")
    for name, fn in SHOTS.items():
        if only and name not in only.split(","):
            continue
        fn()
