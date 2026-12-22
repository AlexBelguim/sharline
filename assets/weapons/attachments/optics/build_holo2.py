"""The holo sight, full rework (DIRECTION_LOG 84): the same window, frame width and eye point as build_optics.py's
holo, with a real rear control plate, battery cap, mount hardware and a baked worn finish (gunlib).

  python holo_sheets.py
  blender -b --factory-startup -P build_holo2.py -- [--dry]

The reticle is no longer a picture on the glass: `_Reticle` is a pane the size of the window, and the game draws the
aiming mark on it at infinity (game/assets/shaders/reticle.wgsl).
"""
import os
import shutil
import sys
import types

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "gunlib"))
src = open(os.path.join(HERE, "build_optics.py"), encoding="utf-8").read()
src = src[:src.rindex("\nmain()")]
assert "WR * s, off, 4, WC" in src
src = src.replace("WR * s, off, 4, WC", "WR * s, off, 12, WC")       # round window corners
exec(compile(src, os.path.join(HERE, "build_optics.py"), "exec"), globals())
import gunlib as G  # noqa: E402

DRY = "--dry" in ARGS
WORK = os.path.join(HERE, "_work", "rework")
SH = os.path.join(HERE, "textures", "rework")
GAME = os.path.join(PROJECT, "game", "assets", "models", "weapons", "optics")
os.makedirs(WORK, exist_ok=True)

bc.reset_scene()
col = bc.collection("ATT_optic_holo")
M = {k: bpy.data.materials.new("M_ATT_" + v) for k, v in dict(
    graphite="Graphite", bone="Paint", gunmetal="Gunmetal", rubber="Rubber", dark="Dark", lining="Lining").items()}
M["reflex"] = gmat("M_ATT_ReflexGlass", (0.03, 0.07, 0.09), 0.03, 0.0, coat=0.35, alpha=0.30)
M["glint"] = decal_mat("M_ATT_IceGlint", glint_texture("T_ATT_IceGlint"), 1.2)
M["ret_holo"] = gmat("M_ATT_ReticleHolo", (0.0, 0.0, 0.0), 0.5, alpha=0.01)
M["ret_holo_half_moa"] = 10.0
M["glow"] = gmat("M_ATT_Glow", (0.02, 0.10, 0.12), 0.3, emission=(0.10, 0.80, 1.0), strength=2.0)

d = build_holo(col, M)
P = "ATT_optic_holo"
SL, YR, YF, YD, HWF = 0.0450, 0.0335, 0.0185, -0.0335, 0.0199 * 1.3

body = []
for o in d["body"]:
    if any(k in o.name for k in ("BatteryDoor", "DoorLatch")):
        bpy.data.objects.remove(o, do_unlink=True)
    else:
        body.append(o)


def part(o, w=0.0004, seg=2):
    bevel(o, w, seg)
    body.append(o)
    return o


# rear control plate: a dark plate with two rubber buttons, a charge display between them (bars, never a number) and
# two screws. Everything stays under 1.2 mm proud of the rear face, like the old door.
plate = prism(P + "_CtlPlate", rrect(0, 0.0232, 0.0158, 0.0090, 0.0022, 4), "Y", YR - 0.0004, YR + 0.0004, M["graphite"], col)
part(plate, 0.0003)
for s in (1, -1):
    x = s * 0.0085
    b = prism(P + "_Button", rrect(x, 0.0236, 0.0036, 0.0046, 0.0016, 4), "Y", YR, YR + 0.0012, M["rubber"], col)
    part(b, 0.0005)
    a = [(x - 0.0016, 0.0236 - s * 0.0010), (x + 0.0016, 0.0236 - s * 0.0010), (x, 0.0236 + s * 0.0016)]
    cut(b, prism("_c", a if s > 0 else a[::-1], "Y", YR + 0.0008, YR + 0.002), transfer_mat=M["dark"])
    body.append(screw_head(P + "_CtlScrew", (s * 0.0138, YR + 0.0003, 0.0298), "Y", 1, 0.0011, 0.0006, M["gunmetal"], col))
    body.append(screw_head(P + "_CtlScrew", (s * 0.0138, YR + 0.0003, 0.0166), "Y", 1, 0.0011, 0.0006, M["gunmetal"], col))
bez = prism(P + "_Disp", rrect(0, 0.0236, 0.0030, 0.0050, 0.0009, 3), "Y", YR, YR + 0.0009, M["gunmetal"], col)
cut(bez, prism("_c", rrect(0, 0.0236, 0.0023, 0.0043, 0.0005, 3), "Y", YR + 0.0005, YR + 0.002), transfer_mat=M["lining"])
part(bez, 0.0002, 1)
for i in range(4):
    z = 0.0236 - 0.0031 + i * 0.00207
    body.append(prism(P + "_Bar", rrect(0, z, 0.0016, 0.00062, 0.0002, 1), "Y", YR + 0.0004, YR + 0.0006,
                      M["glow"] if i < 3 else M["dark"], col))

# transverse battery cap on the shooter's left, with a coin slot and a retaining lanyard lug
yb, zb = 0.0100, 0.0196
cap = lathe(P + "_Battery", [(0, HWF - 0.001), (0.0060, HWF - 0.001), (0.0060, HWF + 0.0008), (0.0055, HWF + 0.0010, "k"),
                             (0.0055, HWF + 0.0032, "k"), (0.0048, HWF + 0.0040), (0, HWF + 0.0040)], "X", (0, yb, zb),
            steps=36, mats=M["graphite"], col=col, knurl=0.0004)
cut(cap, box("_c", HWF + 0.0030, HWF + 0.006, yb - 0.0034, yb + 0.0034, zb - 0.0005, zb + 0.0005), transfer_mat=M["dark"])
smooth(cap, 30)
body.append(cap)
part(prism(P + "_Lug", rrect(yb - 0.0095, zb, 0.0022, 0.0026, 0.0009, 3), "X", HWF - 0.0005, HWF + 0.0016, M["graphite"], col))
# recoil lug and a second cross bolt through the mount
part(box(P + "_Lug2", -0.0150, 0.0150, YD - 0.0014, YD + 0.0004, 0.0024, 0.0080, M["graphite"], col), 0.0005)
body.append(screw_head(P + "_LugScrew", (0.0095, YD - 0.0014, 0.0052), "Y", -1, 0.0018, 0.0008, M["gunmetal"], col))
body.append(screw_head(P + "_LugScrew", (-0.0095, YD - 0.0014, 0.0052), "Y", -1, 0.0018, 0.0008, M["gunmetal"], col))
d["body"] = body

# the aiming pane: the window's outline just behind the glass, one face to the eye
YG, TILT = YR - 0.0050, -4
for o in d["reticle"]:
    bpy.data.objects.remove(o, do_unlink=True)
k = 1.0 + (1.3 * 1.02 - 1.0) * (YR - YG) / 0.0150
bm = bmesh.new()
pts = rrect(0.0, SL + 0.00275 * k, 0.0175 * k, 0.01225 * k, 0.0045 * k, 12, (1.35, 1.35, 1.0, 1.0))
f = bm.faces.new([bm.verts.new((x, YG + 0.0009, z)) for x, z in pts])
bm.normal_update()
if f.normal.y < 0:
    bmesh.ops.reverse_faces(bm, faces=[f])
pane = _new_obj(P + "_Reticle", bm, M["ret_holo"], col)
rotate_x(pane, TILT, (YG, SL))
bc.smart_uv(pane)
d["reticle"] = [pane]
d["reticle_desc"] = "drawn by the game at infinity (reticle.wgsl, weapon_models.ron optics.reticles)"
d["reticle_moa"] = {}

root, parts, ads, (mn, mx) = finalize("optic_holo", col, d)
near_check("optic_holo", dict(parts=parts, d=d, ads=ads, root=root))
bod = parts["Body"]
bc.apply_modifiers(bod)
G.atlas([bod], size=1024)
sheets = G.Sheets(left=os.path.join(SH, "holo_left.png"), right=os.path.join(SH, "holo_right.png"),
                  top=os.path.join(SH, "holo_top.png"), rear=os.path.join(SH, "holo_rear.png"),
                  box=(-0.045, 0.045, -0.010, 0.075), top_box=(-0.045, 0.045, -0.030, 0.030),
                  rear_box=(-0.030, 0.030, -0.010, 0.075))
G.bake([bod], "ATT_optic_holo", WORK, size=1024, sheets=sheets, bevel=0.0004, edge_m=0.0009)
print("TRIS", G.log("body tris", sum(len(p.vertices) - 2 for p in bod.data.polygons)))
if not DRY:
    path = os.path.join(HERE, "ATT_optic_holo.glb")
    G.export_glb(path, [root] + list(root.children_recursive))
    shutil.copyfile(path, os.path.join(GAME, "ATT_optic_holo.glb"))
G.studio()
R = os.path.join(HERE, "renders")
G.shoot(os.path.join(R, "holo_rework_rear.png"), (0.075, 0.165, 0.10), (0, 0.0, 0.030), 32, (1600, 1200))
G.shoot(os.path.join(R, "holo_rework_front.png"), (0.13, -0.15, 0.09), (0, 0.0, 0.028), 32, (1600, 1200))
G.shoot(os.path.join(R, "holo_rework_right.png"), (-0.17, 0.07, 0.07), (0, 0.0, 0.028), 32, (1600, 1200))
G.shoot(os.path.join(R, "holo_rework_eye.png"), (0, YR + 0.05, SL), (0, -1, SL), 82, (1920, 1080))
