"""AR-7 MAKO, full rework (DIRECTION_LOG 84): the receiver geometry of build_mako.py plus real fasteners, a finned
barrel shroud, a steel rear plate and stock hardware, finished with baked wear, engravings and markings (gunlib).

  python mako_sheets.py                                    # draws the side sheets
  blender -b --factory-startup -P build_mako2.py -- [--part=base,stock_standard,...] [--no-pictures] [--dry]

Node names, origins, sockets, extras and clearances are build_mako.py's: the game and the hold rely on them.
"""
import json
import math
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
src = open(os.path.join(HERE, "build_mako.py"), encoding="utf-8").read()
src = src[:src.rindex("\nmain()")]
exec(compile(src, os.path.join(HERE, "build_mako.py"), "exec"), globals())
import types  # noqa: E402

import gunlib as G  # noqa: E402

sys.modules["render_mako"] = types.SimpleNamespace(run=lambda *a, **k: None)     # the old turntables are not wanted

GAME = os.path.join(PROJECT, "game", "assets", "models", "weapons", "mako")
WORK = os.path.join(HERE, "_work", "rework")
os.makedirs(WORK, exist_ok=True)
SHEET = os.path.join(HERE, "textures")
SHEETS = G.Sheets(left=os.path.join(SHEET, "sheet_left.png"), right=os.path.join(SHEET, "sheet_right.png"),
                  top=os.path.join(SHEET, "sheet_top.png"), box=(-0.60, 0.30, -0.20, 0.10),
                  top_box=(-0.60, 0.30, -0.03, 0.03), top_from=0.070)


def mag_sheets(key):
    f = [os.path.join(SHEET, f"sheet_{key}_{s}.png") for s in ("left", "right")]
    return G.Sheets(left=f[0], right=f[1], box=(-0.26, -0.06, -0.26, 0.02)) if os.path.exists(f[0]) else None


ONLY = str(FLAG["--part"]).split(",") if "--part" in FLAG else None


def slot(name):
    m = bpy.data.materials.new(name)
    m.diffuse_color = (0.05, 0.05, 0.05, 1)
    return m


M["warm"] = slot("M_MAKO_Warm")


def screw(name, face, y, z, sgn, r=0.0030, h=0.0014, col=BASE, mat=None):
    """A socket-head screw on a side face at x = face, pointing to sgn X, with a real hex socket and washer."""
    s = L.lathe_y(name, [(0, -0.0010), (r * 1.35, -0.0010), (r * 1.35, 0.0004), (r, 0.0004), (r, h - 0.0004),
                         (r - 0.0004, h), (0, h)], 0.0, 1, steps=18, mat=mat or M["gunmetal"])
    k = L.lathe_y("_hx", [(0, h - 0.0009), (r * 0.56, h - 0.0009), (r * 0.56, h + 0.001), (0, h + 0.001)], 0.0, 1,
                  steps=6, mat=M["dark"])
    L.boolean(s, k)
    L.clean(s)
    L.finish(s, bevel=0, smooth_angle=35, uv=False)
    L.rotate(s, "Z", -90 if sgn > 0 else 90)       # +Y -> sgn X
    L.move(s, (face, y, z))
    to_col(s, col)
    return s


def add(ob, extra):
    """Joins finished detail parts into a finished part, keeping its name, origin and properties."""
    if ob.modifiers:
        bc.apply_modifiers(ob)
    loc = ob.matrix_world.translation.copy()
    props = {k: ob[k] for k in ob.keys() if not k.startswith("_")}
    name = ob.name
    ob = L.join([ob] + extra, name)
    for k, v in props.items():
        ob[k] = v
    L.finish(ob, bevel=0, smooth_angle=35, uv=False)
    if loc.length > 1e-6:
        L.set_origin(ob, loc)
    return ob


def swap(ob, old, new):
    for i, m in enumerate(ob.data.materials):
        if m == old:
            ob.data.materials[i] = new


# ----------------------------------------------------------------------------------------- the reworked parts
_handguard, _barrel, _grip, _tube, _std = (build_handguard, build_barrel, build_grip, build_buffer_tube,
                                          build_stock_standard)


def build_handguard():
    hg = _handguard()
    swap(hg, M["graphite"], M["warm"])
    ex = []
    for sgn in (1, -1):
        for y, z in ((-0.1755, 0.0315), (-0.1755, 0.0632)):
            ex.append(screw("_sc", sgn * 0.0230, y, z, sgn))
        # a clamp rib over the seam between handguard and receiver
        rib = P("_cr", [(-0.1905, 0.0275), (-0.1880, 0.0255), (-0.1700, 0.0255), (-0.1700, 0.0275)],
                *sorted((sgn * 0.0226, sgn * 0.0242)), M["warm"])
        L.finish(rib, bevel=0.0004, segs=1, uv=False)
        ex.append(rib)
        # steel nose bumpers at the muzzle end
        nb = P("_nb", L.round_poly([(-0.4945, 0.0580), (-0.4945, 0.0420), (-0.4885, 0.0420), (-0.4860, 0.0450),
                                    (-0.4860, 0.0550), (-0.4885, 0.0580)], 0.0008, 2),
               *sorted((sgn * 0.0226, sgn * 0.0240)), M["graphite"])
        L.finish(nb, bevel=0.0004, segs=1, uv=False)
        ex.append(nb)
    return add(hg, ex)


def build_barrel():
    """The barrel inside a finned shroud: the slots now show steel fins instead of an empty tube."""
    br = _barrel()
    ex = []
    y = -0.476
    while y < -0.200:
        if not -0.412 < y < -0.384:
            f = L.lathe_y("_fin", [(0, 0), (0.0136, 0), (0.0136, 0.0022), (0, 0.0022)], y, 1, c=(0, BORE_Z), steps=16,
                          mat=M["gunmetal"])
            L.finish(f, bevel=0, smooth_angle=35, uv=False)
            ex.append(f)
        y += 0.0080
    return add(br, ex)


def build_buffer_tube():
    """Adds a steel rear plate with a sling loop between the receiver and the castle nut."""
    tb = _tube()
    pl = S("_pl", L.round_poly([(-0.0165, 0.0360), (0.0165, 0.0360), (0.0165, 0.0620), (0.0090, 0.0680),
                                (-0.0090, 0.0680), (-0.0165, 0.0620)], 0.003, 3), 0.0305, 0.0355, M["gunmetal"])
    L.finish(pl, bevel=0.0006, segs=1, uv=False)
    return add(tb, [pl])


def build_stock_standard():
    st, kids = _std()
    ex = []
    for sgn in (1, -1):
        cup = L.lathe_y("_qd", [(0, -0.0010), (0.0068, -0.0010), (0.0068, 0.0006), (0.0062, 0.0012), (0.0048, 0.0012),
                                (0.0046, 0.0002), (0, 0.0002)], 0.0, 1, steps=24, mat=M["gunmetal"])
        L.finish(cup, bevel=0, smooth_angle=35, uv=False)
        L.rotate(cup, "Z", -90 if sgn > 0 else 90)
        L.move(cup, (sgn * 0.0205, 0.1555, 0.0510))
        to_col(cup, COL["MAKO_stock_standard"])
        ex.append(cup)
    return add(st, ex), kids


# ---------------------------------------------------------------------------------------------------- finishing
def finish_group(key, objs, size, extra=(), weights=None):
    meshes = [o for o in objs if o.type == "MESH"]
    others = [o for o in extra if o.type == "MESH"]
    G.atlas(meshes, size=size, weights=weights)
    G.bake(meshes, f"MAKO_{key}", WORK, size=size, sheets=mag_sheets(key) if "mag" in key else SHEETS, extra=others)


def export_everything(root, base, sock_objs, parts):
    for o in bpy.data.objects:
        o.hide_render = False
    vl = bpy.context.view_layer
    groups = {"base": ([root] + base + sock_objs, 2048)}
    for key, (m, kids) in parts.items():
        groups[key] = ([m] + list(kids), 1024)
    for key, (objs, size) in groups.items():
        if ONLY and key not in ONLY:
            continue
        finish_group(key, objs, size, weights={"BufferTube": 0.8, "Barrel": 0.7, "RailBottom": 0.6,
                                               "ChargingHandle": 1.25, "Stack": 0.8})
    if not FLAG.get("--no-pictures"):
        pictures(parts)
    if FLAG.get("--dry"):
        return
    for key, (objs, _) in groups.items():
        if ONLY and key not in ONLY:
            continue
        fn = "mako_base" if key == "base" else f"MAKO_{key}"
        m = objs[0]
        loc = m.location.copy()
        m.location = (0, 0, 0)
        vl.update()
        path = os.path.join(HERE, fn + ".glb")
        G.export_glb(path, objs)
        shutil.copyfile(path, os.path.join(GAME, fn + ".glb"))
        m.location = loc
        vl.update()
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(WORK, "mako_rework.blend"), compress=True)


def pictures(parts):
    G.studio()
    for key, (m, kids) in parts.items():
        hide = key not in ("stock_standard", "mag_30")
        for o in [m] + list(kids):
            o.hide_render = hide
    out = os.path.join(HERE, "renders")
    G.shoot(os.path.join(out, "rework_left.png"), (1.15, -0.55, 0.30), (0, -0.135, 0.01), 36, (1920, 1080))
    G.shoot(os.path.join(out, "rework_right.png"), (-1.10, -0.10, 0.22), (0, -0.135, 0.005), 38, (1920, 1080))
    G.shoot(os.path.join(out, "rework_fp.png"), (0.075, 0.33, 0.21), (0.0, -0.10, 0.03), 58, (1920, 1080))
    G.shoot(os.path.join(out, "rework_close.png"), (0.30, -0.02, 0.10), (0, -0.075, 0.025), 42, (1920, 1080))


main()
