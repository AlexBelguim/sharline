"""Finishes a round-5 gun like the MAKO (DIRECTION_LOG 84): runs the gun's own builder with extra detail parts, then
gives each exported file one atlas with baked wear, engravings and markings (gunlib) instead of the flat materials.

A gun's build_<gun>2.py calls `run(...)`. Node names, origins, sockets and extras stay the builder's, so the game's
poses and the hold are untouched. The old `_base_lod1` files are not made any more: the game never loads them.
"""
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
import r5lib as R  # noqa: E402
from r5lib import L, bc, bpy  # noqa: E402

import gunlib as G  # noqa: E402

ONLY = str(R.FLAG["--part"]).split(",") if "--part" in R.FLAG else None


PENDING = []             # (part name, its detail parts): joined after the bake


def add(ob, extra):
    """Gives a part its detail parts. They are baked as objects of their own (joined, the part's skin inside them
    would count as an edge and bake them bare) and joined into the part just before its export."""
    for o in extra:
        if o.modifiers:
            bc.apply_modifiers(o)
    PENDING.append((ob.name, extra))
    return ob


def details(meshes):
    return [(o, [e for name, ex in PENDING if name == o.name for e in ex]) for o in meshes]


def join_details(pairs):
    """The part's name, origin, properties and children stay."""
    for o, ex in pairs:
        if ex:
            G.select([o] + ex)
            bpy.ops.object.join()


def screw(mat, face, y, z, sx, r=0.0030, h=0.0016, sides=6):
    """A socket-head screw with a washer and a real hex socket on the side face at |x| = face."""
    s = L.lathe_y("_hs", [(0, -0.0010), (r * 1.4, -0.0010), (r * 1.4, 0.0004), (r, 0.0004), (r, h - 0.0004),
                          (r - 0.0004, h), (0, h)], 0.0, 1, steps=18, mat=mat)
    k = L.lathe_y("_hk", [(0, h - 0.0010), (r * 0.56, h - 0.0010), (r * 0.56, h + 0.001), (0, h + 0.001)], 0.0, 1,
                  steps=sides, mat=mat)
    L.boolean(s, k)
    L.clean(s)
    L.finish(s, bevel=0, smooth_angle=35, uv=False)
    L.rotate(s, "Z", -90 if sx > 0 else 90)
    L.move(s, (sx * face, y, z))
    return s


def plate(mat, pts, x0, x1, sx, bevel=0.0004):
    """A flat plate on a side face: `pts` in (y, z), from |x| = x0 to x1, its back 4 mm deeper: a thin
    part would bake as bare metal all over."""
    p = R.P("_pl", pts, *sorted((sx * (x0 - 0.004), sx * x1)), mat)
    L.finish(p, bevel=bevel, segs=1, uv=False)
    return p


def fins(mat, y0, y1, r, z, pitch=0.0085, width=0.0024, x=0.0):
    """Steel cooling fins round a barrel, seen through the slots of the part over it."""
    out = []
    y = y0
    while y < y1:
        f = L.lathe_y("_fin", [(0, 0), (r, 0), (r, width), (0, width)], y, 1, c=(x, z), steps=16, mat=mat)
        L.finish(f, bevel=0, smooth_angle=35, uv=False)
        out.append(f)
        y += pitch
    return out


def hose(mat, pts, r, ferrule=None):
    """A bent cable through `pts` (metres), with steel ferrules at its ends when `ferrule` is a material."""
    cu = bpy.data.curves.new("_hose", "CURVE")
    cu.dimensions = "3D"
    cu.bevel_depth, cu.bevel_resolution, cu.resolution_u = r, 2, 5
    sp = cu.splines.new("BEZIER")
    sp.bezier_points.add(len(pts) - 1)
    for bp, p in zip(sp.bezier_points, pts):
        bp.co = p
        bp.handle_left_type = bp.handle_right_type = "AUTO"
    ob = bpy.data.objects.new("_hose", cu)
    bpy.context.scene.collection.objects.link(ob)
    G.select([ob])
    bpy.ops.object.convert(target="MESH")
    ob = bpy.context.object
    ob.data.materials.clear()
    ob.data.materials.append(mat)
    L.finish(ob, bevel=0, smooth_angle=50, uv=False)
    out = [ob]
    if ferrule:
        for p in (pts[0], pts[-1]):
            f = L.lathe_y("_fr", [(0, -0.004), (r * 1.5, -0.004), (r * 1.7, -0.003), (r * 1.7, 0.003), (r * 1.5, 0.004),
                                  (0, 0.004)], 0.0, 1, steps=14, mat=ferrule)
            L.finish(f, bevel=0, smooth_angle=35, uv=False)
            L.move(f, p)
            out.append(f)
    return out


def run(builder, sheets, wrap, shots=None, sizes=None, weights=None, hide=(), stop=True, tag="rework"):
    """builder: the gun's build script. sheets(key) -> gunlib.Sheets for an exported file. wrap(ns): replaces build
    functions in the script's namespace before its main() runs. shots: (name, eye, target, fov) of the pictures.
    hide: parts left out of them. stop: False when the builder exports more after its .blend (copies of the baked
    parts, exported as they are)."""
    folder = os.path.dirname(os.path.abspath(builder))
    work = os.path.join(folder, "_work", "rework")
    os.makedirs(work, exist_ok=True)
    src = open(builder, encoding="utf-8").read()
    src = src[:src.rindex("\nmain()")]
    ns = {"__name__": "gun", "__file__": os.path.abspath(builder)}
    dry = bool(R.FLAG.get("--dry"))
    done, baked = {}, set()

    def export_set(path, objs, fbx=True):
        key = os.path.basename(path)
        meshes = R.meshes(objs)
        if key.endswith("_lod1") or (ONLY and not any(o in key for o in ONLY)):
            return path + ".glb"
        if all(m.name in baked or m.use_nodes and m.name.endswith("SpinBlur") for o in meshes for m in o.data.materials):
            G.export_glb(path + ".glb", objs) if not dry else None
            return path + ".glb"
        for o in meshes:                    # collections may be hidden from the view layer
            o.hide_render = False
            if o.modifiers:
                bc.apply_modifiers(o)
        size = (sizes or {}).get(key, 2048 if key.endswith("_base") else 1024)
        w = {"Barrel": 0.7, "RailUnder": 0.6, "Stack": 0.8, "Round": 0.8}
        w.update(weights or {})
        for lc in bpy.context.view_layer.layer_collection.children:
            lc.hide_viewport = False
        # a part is exported with its mount at the origin: bake it where it sits on the gun
        root = next(o for o in objs if o.parent is None or o.parent not in objs)
        at = done.get("_loc", {}).get(root.name)
        if at is not None:
            root.location = at
            bpy.context.view_layer.update()
        pairs = details(meshes)
        every = meshes + [e for _, ex in pairs for e in ex]
        G.atlas(every, size=size, weights=w)
        gm = G.bake(every, key.replace("_base", "").upper() if key.endswith("_base") else key, work, size=size,
                    sheets=sheets(key))
        baked.add(gm.name)
        join_details(pairs)
        G.log(key, "triangles", R.tri_count(objs))
        done[key] = objs
        if at is not None:
            root.location = (0, 0, 0)
            bpy.context.view_layer.update()
        if not dry:
            G.export_glb(path + ".glb", objs)
        return path + ".glb"

    def export_part(path, main_o, fbx=True):
        done.setdefault("_loc", {})[main_o.name] = main_o.location.copy()
        loc = main_o.location.copy()
        main_o.location = (0, 0, 0)
        bpy.context.view_layer.update()
        p = export_set(path, R.descendants(main_o), fbx)
        main_o.location = loc
        bpy.context.view_layer.update()
        return p

    def copy_to_game(src_glb, sub):
        if dry or src_glb.endswith("_lod1.glb") or (ONLY and not any(o in os.path.basename(src_glb) for o in ONLY)):
            return src_glb
        dst = os.path.join(R.GAME_MODELS, sub, os.path.basename(src_glb))
        shutil.copyfile(src_glb, dst)
        return dst

    def save_blend(path, tex_dir):
        if shots and not R.FLAG.get("--no-pictures"):
            G.studio()
            for key, objs in done.items():
                if key == "_loc":
                    continue
                for o in R.meshes(objs):
                    o.hide_render = any(h in key for h in hide)
            for name, eye, target, fov in shots:
                G.shoot(os.path.join(R.HERE, "renders", f"rework_{name}.png"), eye, target, fov, (1920, 1080))
        if not dry:
            bpy.ops.wm.save_as_mainfile(filepath=os.path.join(work, f"{tag}.blend"), compress=True)
        sys.stdout.flush()
        if stop:
            os._exit(0)                     # nothing after this is wanted (the lod1 and its counts)

    R.export_set, R.export_part, R.copy_to_game, R.save_blend = export_set, export_part, copy_to_game, save_blend
    exec(compile(src, builder, "exec"), ns)
    wrap(ns)
    ns["main"]()
