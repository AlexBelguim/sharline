"""A docker holding his gun: across the body as in the approved picture, and seated the way the game does it
(robot_hold.py), with the numbers of the game's hold.
blender -b FILE.blend --factory-startup -P hold_docker.py -- PREFIX GUN OUT_DIR [samples]"""
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402
import robot_hold as H  # noqa: E402
import robot_lib as R  # noqa: E402

import importlib  # noqa: E402

P, GUN, out, smp = (sys.argv[sys.argv.index("--") + 1:] + ["32"])[:4]
out, smp = Path(out), int(smp)
OFFSET = importlib.import_module(f"frame_{P.lower()}").GUN_OFFSET
rig, lod0 = bpy.data.objects[f"{P}_Rig"], bpy.data.objects[f"{P}_LOD0"]
for ob in bpy.data.objects:
    if ob.type == "MESH":
        ob.hide_render = ob is not lod0
R.studio(exposure=-0.75)
bpy.context.scene.view_settings.look = "None"
bpy.context.scene.view_settings.view_transform = "Standard"
# The docker's own occlusion group has the name the importer looks for, without the sockets it wants.
for ng in bpy.data.node_groups:
    if ng.name == "glTF Material Output":
        ng.name = "docker occlusion"
hold = H.Hold(rig, P)
row = next(g for g in H.MODELS["guns"] if g["prefix"] == GUN)
hold.assemble(row, [p for p in (H.default_part(c, row["weapon"]) for c in ("mag", "stock")) if p])
top = max((lod0.matrix_world @ v.co).z for v in lod0.data.vertices)
M_ = importlib.import_module(f"frame_{P.lower()}")
c = Vector((0, 0, 0.90 / getattr(M_, "SCALE", 1.0)))
tall = 1.86 / getattr(M_, "SCALE", 1.0)  # one scale for all three, as the game shows them

# As the game seats it.
for name, clip, t, pitch, low in (("idle", "Idle", 0.0, 0.0, False), ("aim", "Idle", 0.0, 20.0, False),
                                  ("crouch", "Crouch_Idle", 0.0, 0.0, False), ("run", "Jog_F", 0.3, 0.0, False)):
    hold.pose_clip(clip, t, pitch, low)
    n = hold.hold(OFFSET, pitch, low)
    sh = H.torso_shells(lod0)
    print("[robot] hold", P, GUN, name, n, "in", H.stock_in_torso(hold, sh), "boxes", H.box_hits(hold, sh))
    if smp and name in ("idle", "aim"):
        R.shoot(out / f"hold_{name}.png", (-0.75, -1, 0.05), c, top * 1.08, res=(700, 1060), lens=85, samples=smp)

# As the picture has it: the butt by the right ribs, the muzzle down across the left thigh.
rig.animation_data.action = None
R.a_pose(rig, deg=74.0, elbow=0.0, legs=5.0)
for bone, ang in (("neck_01", 0), ("head", 0)):
    pb = rig.pose.bones[bone]
    h = pb.head.copy()
    pb.matrix = Matrix.Translation(h) @ Matrix.Rotation(math.radians(ang), 4, "Z") @ Matrix.Translation(-h) @ pb.matrix
    hold.update()
for bone, ang in (("thigh_r", -24), ("thigh_l", 24)):  # toes turned out, as he stands in the picture
    pb = rig.pose.bones[bone]
    h = pb.head.copy()
    pb.matrix = Matrix.Translation(h) @ Matrix.Rotation(math.radians(ang), 4, "Z") @ Matrix.Translation(-h) @ pb.matrix
    hold.update()
g = hold.gun
aim = Vector((0.70, -0.16, -0.70)).normalized()  # where the muzzle (the gun's -Y) points
right = aim.cross(Vector((0, 0, 1))).normalized()
rot = Matrix((right, -aim, right.cross(aim))).transposed()
if rot.determinant() < 0:
    rot.col[0] = -rot.col[0]
butt = Vector((-0.20, -0.24, top * 0.690))
g["root"].matrix_world = Matrix.Translation(butt - rot @ g["butt"]) @ rot.to_4x4()
hold.update()
kr, kl = H.grip(g["right_kind"], True), H.grip(g["support_kind"], False)
mr = hold.reach("r", g["root"].matrix_world @ H.frame_b(H.grip_place(kr)), (-0.20, 0.12, -0.45))
for _ in range(30):  # the gun slides back along its bore until the left hand is on it
    ml = hold.reach("l", g["left"].matrix_world @ H.frame_b(H.grip_place(kl)), (0.22, 0.05, -0.45))
    if ml < 0.004:
        break
    g["root"].matrix_world = Matrix.Translation(-aim * 0.012) @ g["root"].matrix_world
    hold.update()
    mr = hold.reach("r", g["root"].matrix_world @ H.frame_b(H.grip_place(kr)), (-0.20, 0.12, -0.45))
for side, kind in (("r", kr), ("l", kl)):
    pose = H.HANDS["poses"].get(kind["pose"])
    if pose:
        hold.pose_fingers(hold.hands[side], pose)
hold.update()
print("[robot] picture stance", P, GUN, "miss", round(mr, 3), round(ml, 3))
if smp: R.shoot(out / "hold_ref.png", (-0.50, -1, 0.02), c, tall, res=(900, 1400), lens=85, samples=smp)
