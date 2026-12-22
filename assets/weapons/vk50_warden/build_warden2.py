"""VK-50 WARDEN, full rework (DIRECTION_LOG 84): the geometry of build_warden.py plus real fasteners, a finned heat
sleeve under the handguard, steel wear plates and a brass deflector, finished with baked wear, engravings and
markings (gunlib).

  python warden_sheets.py                                  # draws the side sheets
  sh ../gunlib/blender_run.sh build_warden2.py [--part=base,ss,sf,m5,m8] [--no-pictures] [--dry]

Node names, origins, sockets, extras and clearances are build_warden.py's: the game and the hold rely on them.
"""
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OPTS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
sys.argv = [sys.argv[0], "--"]                 # build_warden.py parses its own arguments
sys.path.insert(0, os.path.join(HERE, "..", "gunlib"))
__name__ = "warden_defs"                       # definitions only: its main() does not run
exec(compile(open(os.path.join(HERE, "build_warden.py"), encoding="utf-8").read(),
             os.path.join(HERE, "build_warden.py"), "exec"), globals())
import gunlib as K  # noqa: E402

GAME = os.path.abspath(os.path.join(HERE, "..", "..", "..", "game", "assets", "models", "weapons", "warden"))
WORK = os.path.join(HERE, "_work", "rework")
SHEET = os.path.join(HERE, "textures")
ONLY = next((o.split("=")[1].split(",") for o in OPTS if o.startswith("--part=")), None)
os.makedirs(WORK, exist_ok=True)


def sheet(n):
    return os.path.join(SHEET, f"sheet_{n}.png")


SHEETS = K.Sheets(left=sheet("left"), right=sheet("right"), top=sheet("top"), box=(-1.12, 0.34, -0.13, 0.12),
                  top_box=(-0.66, -0.09, -0.03, 0.03), top_from=0.114)


def mag_sheets(cap):
    return K.Sheets(left=sheet(f"mag_{cap}_left"), right=sheet(f"mag_{cap}_right"), box=(-0.31, -0.14, -0.13, 0.05))


PENDING = []


def add(ob, extra):
    """Gives a part its detail parts. They bake as objects of their own (joined, the part's skin inside them would
    count as an edge and bake them bare) and join it just before the export."""
    PENDING.append((ob.name, extra))
    return ob


def screw(M, face, y, z, sx, r=0.0040, h=0.0026):
    """A socket-head screw with a washer and a real hex socket on the side face at |x| = face."""
    prof = [(0, -0.0010), (r * 1.4, -0.0010), (r * 1.4, 0.0006), (r, 0.0006), (r, h - 0.0005), (r - 0.0005, h), (0, h)]
    s = lathe_dir("_hs", prof, (sx * face, y, z), (sx, 0, 0), steps=18, mat=M["GM"], angle=35)
    k = lathe_dir("_hk", [(0, h - 0.0014), (r * 0.58, h - 0.0014), (r * 0.58, h + 0.002), (0, h + 0.002)],
                  (sx * face, y, z), (sx, 0, 0), steps=6, mat=M["GM"], angle=35)
    cut(s, k)
    smooth(s, 35)
    return s


def plate(M, pts, x0, x1, sx, mat="GM", bevel=0.0005):
    # its back lies 4 mm deep: just under the surface it would count as an edge and bake as bare metal
    p = prism("_pl", pts, "X", *sorted((sx * (x0 - 0.003), sx * x1)), M[mat])
    finish(p, bevel, 1)
    return p


_base, _ss, _sf = build_base, build_stock_standard, build_stock_folding


def build_base(M, col):
    statics, trig, bolt = _base(M, col)
    by = {o.name: o for o in statics}
    hg, cha, rec, brk = [], [], [], []
    for sx in (1, -1):
        for z in (0.052, 0.075):
            hg.append(screw(M, HG_W, -0.352, z, sx))
        # steel wear plate along the raked nose
        hg.append(plate(M, round_poly([(-0.6660, 0.0500), (-0.6555, 0.0500), (-0.6400, 0.0715), (-0.6505, 0.0715)],
                                      0.001, 2), HG_W - 0.0010, HG_W + 0.0014, sx))
        # a clamp rib over the seam between handguard and receiver
        hg.append(plate(M, [(-0.3430, 0.0450), (-0.3365, 0.0450), (-0.3365, 0.0870), (-0.3430, 0.0870)],
                        HG_W - 0.0010, HG_W + 0.0012, sx, "G"))
        for y, z in ((-0.321, 0.044), (-0.072, 0.040)):
            cha.append(screw(M, CH_W, y, z, sx, 0.0046, 0.0030))
        for y in (-1.0090,):
            for z in (0.0600, 0.0900):
                brk.append(screw(M, 0.026, y, z, sx, 0.0026, 0.0014))
    # brass deflector behind the ejection port
    d = prism("_defl", [(-0.0295, -0.1400), (-0.0360, -0.1330), (-0.0360, -0.1290), (-0.0295, -0.1260)], "Z", 0.0650,
              0.0865, M["GM"])
    finish(d, 0.0008, 1)
    rec.append(d)
    # heat sleeve: steel fins round the barrel, seen through the handguard slots
    fins = []
    y = -0.628
    while y < -0.372:
        fins.append(lathe_y("_fin", [(0, y), (0.0212, y), (0.0212, y + 0.0028), (0, y + 0.0028)], steps=18,
                            mat=M["GM"]))
        y += 0.0105
    add(by["WARDEN_Handguard"], hg)
    add(by["WARDEN_Chassis"], cha)
    add(by["WARDEN_Receiver"], rec)
    add(by["WARDEN_Brake"], brk)
    add(by["WARDEN_Barrel"], fins)
    return statics, trig, bolt


def build_stock_standard(M, col):
    st = _ss(M, col)
    ex = []
    for sx in (1, -1):
        # steel wear plate where the brace meets the upright, bolted through
        ex.append(plate(M, round_poly([(0.1780, -0.0765), (0.2180, -0.0765), (0.2180, -0.0660), (0.1740, -0.0660)],
                                      0.0015, 2), 0.0190, 0.0212, sx, "G"))
        for y in (0.1835, 0.2120):
            ex.append(screw(M, 0.0208, y, -0.0712, sx, 0.0024, 0.0014))
        ex.append(screw(M, 0.0200, 0.1280, 0.0290, sx, 0.0030, 0.0018))
    return add(st, ex)


def build_stock_folding(M, col):
    st = _sf(M, col)
    ex = [screw(M, 0.0200, y, z, sx, 0.0026, 0.0016) for sx in (1, -1) for y, z in ((0.0370, 0.0520), (0.0370, 0.0180))]
    return add(st, ex)


def pictures(B):
    K.studio()
    for key in ("sf", "m8"):
        for o in tree(B[key]):
            o.hide_render = True
    out = os.path.join(HERE, "renders")
    K.shoot(os.path.join(out, "rework_left.png"), (1.65, -1.05, 0.42), (0, -0.39, 0.02), 38, (1920, 1080))
    K.shoot(os.path.join(out, "rework_right.png"), (-1.60, -0.10, 0.35), (0, -0.36, 0.02), 40, (1920, 1080))
    K.shoot(os.path.join(out, "rework_fp.png"), (0.085, 0.36, 0.25), (0.0, -0.25, 0.05), 58, (1920, 1080))
    K.shoot(os.path.join(out, "rework_close.png"), (0.42, -0.10, 0.16), (0, -0.215, 0.035), 42, (1920, 1080))
    K.shoot(os.path.join(out, "rework_close_r.png"), (-0.40, -0.02, 0.17), (0, -0.19, 0.045), 44, (1920, 1080))
    K.shoot(os.path.join(out, "rework_front.png"), (0.42, -1.25, 0.20), (0, -0.88, 0.06), 42, (1920, 1080))


def rework():
    B = build_all()
    for k, sk in (("ss", "Stock"), ("sf", "Stock"), ("m5", "Mag"), ("m8", "Mag")):
        B[k].matrix_world = Matrix.Translation(Vector(SOCKETS[sk]))
    bpy.context.view_layer.update()
    groups = {"base": (base_objs(B), 2048, SHEETS), "ss": (tree(B["ss"]), 1024, SHEETS),
              "sf": (tree(B["sf"]), 1024, SHEETS), "m5": (tree(B["m5"]), 1024, mag_sheets(5)),
              "m8": (tree(B["m8"]), 1024, mag_sheets(8))}
    for key, (objs, size, sh) in groups.items():
        if ONLY and key not in ONLY:
            continue
        meshes = [o for o in objs if o.type == "MESH"]
        pairs = [(o, [e for n, ex in PENDING if n == o.name for e in ex]) for o in meshes]
        every = meshes + [e for _, ex in pairs for e in ex]
        K.atlas(every, size=size, weights={"Barrel": 0.62, "Brake": 0.8, "RailBottom": 0.6, "RailTop": 0.8,
                                            "Receiver": 1.2, "Chassis": 1.2, "Bolt": 1.1, "_Round": 0.8,
                                            "Monopod": 0.5})
        K.bake(every, f"WARDEN_{key}", WORK, size=size, sheets=sh)
        for o, ex in pairs:
            if ex:
                K.select([o] + ex)
                bpy.ops.object.join()
        log(key, "triangles", tri_count(meshes))
    if "--no-pictures" not in OPTS:
        pictures(B)
    if "--dry" in OPTS:
        return
    for key, (objs, _, _) in groups.items():
        if ONLY and key not in ONLY:
            continue
        fn = ("warden_base" if key == "base" else PART_FILES[key]) + ".glb"
        path = os.path.join(HERE, fn)
        if key == "base":
            K.export_glb(path, objs)
        else:
            mw = objs[0].matrix_world.copy()
            objs[0].matrix_world = Matrix.Identity(4)
            bpy.context.view_layer.update()
            K.export_glb(path, objs)
            objs[0].matrix_world = mw
            bpy.context.view_layer.update()
        # the game's folder names its files in lower case
        shutil.copyfile(path, os.path.join(GAME, fn.replace("WARDEN", "warden")))
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(WORK, "warden_rework.blend"), compress=True)


rework()
