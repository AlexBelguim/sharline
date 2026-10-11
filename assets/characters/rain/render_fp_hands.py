"""Review renders of Rain's first-person hands on every gun: `renders/fp_hands_<view>[_<cam>].jpg`.

    blender -b --factory-startup -P assets/characters/rain/render_fp_hands.py [-- --only mako --cams view,zl,zr]

This script poses `_work/rain_arms.blend` (saved by build_rain_arms.py) the way the game poses `rain_arms.glb` in
first person (game/crates/val_etf/src/render/fp_arms.rs and rain_ik.rs). It reads the same data: player_anim.ron
(`first_person`, `hands`), weapon_models.ron and attachments.ron. For each gun:
- the gun is assembled from its GLBs at its hip and aimed viewmodel poses;
- the arms use the same two-bone IK, onto its grip and its support socket;
- the fingers are posed by grip kind;
- it is seen through a camera like the game's viewmodel (68 degrees tall, 16:9).
The `--cam` close-ups look at a hand from the side or from below, to check that the fingers touch what they hold.
The game is never run. Cycles renders on the CPU.

Axes: game space is glTF's (Y up) and Blender's is Z up. K takes a game point to Blender's, and a game frame X to
K X K^-1. The IK and the finger posing use only points, directions and frames, so they run unchanged in Blender's
space, on the bones' Blender matrices.
"""
import argparse
import json
import math
import re
import struct
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Quaternion, Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import rain_common as rc  # noqa: E402
import ron_lite  # noqa: E402

GAME = rc.REPO / "game" / "assets"
K = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))
K_INV = K.inverted()
FACE = Quaternion((0, 1, 0), math.pi)  # weapon_models::face_ahead: half a turn about game Y
VIEWMODEL_FOV = 68.0  # settings.ron mouse.viewmodel_fov (default)
FINGERS = ("index", "middle", "ring", "pinky")


def args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    p = argparse.ArgumentParser()
    p.add_argument("--only", default="", help="render only the combos whose label contains this (a|b: either)")
    p.add_argument("--views", default="hip,ads")
    p.add_argument("--cams", default="view", help="view (the game's); zl, zr (the game's, zoomed on a hand); close-ups: left, right, under, front, rfront")
    p.add_argument("--size", default="640x360")
    p.add_argument("--samples", type=int, default=16)
    p.add_argument("--cols", type=int, default=5)
    p.add_argument("--tag", default="", help="a suffix for the sheet's name")
    p.add_argument("--no-roll", action="store_true", help="the arcs' roll only (before the hinge and twist)")
    p.add_argument("--hide-gun", action="store_true", help="the hands alone (to read the finger poses)")
    p.add_argument("--probe", action="store_true", help="print how single finger turns move the tips, then stop")
    p.add_argument("--rest-fingers", action="store_true", help="the fingers left at rest")
    p.add_argument("--set", action="append", default=[],
                   help="try a value without editing the data: pose.finger=a,b,c or grip.offset=x,y,z (repeatable)")
    return p.parse_args(argv)


A = args()

# ------------------------------------------------------------------------------------------------ math


def frame_b(m):
    """A game frame in Blender's space."""
    return K @ m @ K_INV


def frame_g(m):
    return K_INV @ m @ K


def point_b(v):
    return K.to_3x3() @ Vector(v)


def trs(t=(0.0, 0.0, 0.0), q=None, s=1.0):
    q = q if q is not None else Quaternion()
    return Matrix.Translation(Vector(t)) @ q.to_matrix().to_4x4() @ Matrix.Diagonal((s, s, s, 1.0))


def rot(m):
    return m.to_3x3().normalized().to_quaternion()


def axis_angle(axis, angle):
    return Quaternion(axis, angle) if axis.length > 1e-9 else Quaternion()


def norm_or(v, d):
    return v.normalized() if v.length > 1e-9 else Vector(d)


def grip_place(g):
    """rain_ik::grip_place: `offset`, then `turn` about X, then Y, then Z (degrees), in the gun socket's axes."""
    x, y, z = (math.radians(a) for a in g["turn"])
    q = Quaternion((1, 0, 0), x) @ Quaternion((0, 1, 0), y) @ Quaternion((0, 0, 1), z)
    return trs(g["offset"], q)


def kind_of(rules, default, name):
    return next((r["kind"] for r in rules if r["text"] in name), default)


def plain(name):
    return re.sub(r"\.\d{3}$", "", name)


# ------------------------------------------------------------------------------------------------ data

ANIM = ron_lite.load(GAME / "data" / "player_anim.ron")
MODELS = ron_lite.load(GAME / "data" / "weapon_models.ron")
ATTS = {a["id"]: a for a in ron_lite.load(GAME / "data" / "attachments.ron")["attachments"]}
FP, HANDS = ANIM["first_person"], ANIM["hands"]
for kv in A.set:
    key, val = kv.split("=")
    name, field = key.split(".")
    table = HANDS["poses"] if name in HANDS["poses"] else HANDS["grips"]
    vals = [float(v) for v in val.split(",")]
    table[name][field] = vals if len(vals) > 1 else vals[0]
PARTS = {p["id"]: p for p in MODELS["parts"]}


def grip(kind, right):
    g = HANDS["grips"]
    return g.get(kind) or g[HANDS["default_right"] if right else HANDS["default_support"]]


def default(cat, weapon):
    return next((a["id"] for a in ATTS.values()
                 if a["cat"] == cat and weapon in a.get("default_for", []) and a["id"] in PARTS), None)


def combos():
    out = []
    for gun in MODELS["guns"]:
        w = gun["weapon"]
        optic, mag, stock = default("optic", w), default("mag", w), default("stock", w)
        unders = [None] + [a["id"] for a in ATTS.values() if a["cat"] == "under" and w in a["fits"] and a["id"] in PARTS]
        for view in A.views.split(","):
            for u in unders:
                o = optic
                # Aimed through a magnified optic the view is the scope's (no arms): aimed with a 1x sight instead.
                if view == "ads" and o and PARTS[o].get("scope"):
                    o = "optic_holo"
                parts = [p for p in (o, mag, stock, u) if p]
                label = f"{gun['prefix']} + {u or 'bare'} | {view}" + (f" ({o})" if o != optic else "")
                out.append(dict(gun=gun, parts=parts, under=u, view=view, label=label))
    return [c for c in out if any(o.lower() in c["label"].lower() for o in A.only.split("|"))]


_EXTRAS = {}


def extras(rel):
    """A GLB's node extras by node name (its JSON chunk)."""
    if rel not in _EXTRAS:
        b = (GAME / rel).read_bytes()
        assert b[:4] == b"glTF", f"{rel} is not a GLB (a Git LFS pointer? run git lfs checkout)"
        n = struct.unpack("<I", b[12:16])[0]
        j = json.loads(b[20:20 + n])
        _EXTRAS[rel] = {x.get("name"): x.get("extras", {}) for x in j["nodes"]}
    return _EXTRAS[rel]


# ------------------------------------------------------------------------------------------------ scene

bpy.ops.wm.open_mainfile(filepath=str(rc.WORK / "rain_arms.blend"))
scene = bpy.context.scene
RIG = bpy.data.objects["RAIN_Rig"]
SOCKET = {"r": bpy.data.objects["RAIN_SOCKET_HandR"], "l": bpy.data.objects["RAIN_SOCKET_HandL"]}


def update():
    bpy.context.view_layer.update()


def rest_rig():
    for pb in RIG.pose.bones:
        pb.rotation_mode = "QUATERNION"
        pb.rotation_quaternion = (1, 0, 0, 0)
        pb.location = (0, 0, 0)
        pb.scale = (1, 1, 1)
    update()


# The arms' root as fp_arms places it: at `body`, turned to face ahead, at `scale` (the rig node is at identity).
RIG.matrix_world = frame_b(trs(FP["body"], FACE, FP["scale"]))
rest_rig()
SCALE = FP["scale"]


def bone_world(name):
    return RIG.matrix_world @ RIG.pose.bones[name].matrix


def set_bone_world(name, m):
    RIG.pose.bones[name].matrix = RIG.matrix_world.inverted() @ m
    update()


# ------------------------------------------------------------------------------------------------ fingers


def hand_rig(side):
    """rain_ik::HandRig::new, from the rest pose: each bone's curl hinge, the palm normal and its spread turn in
    its own frame, and the thumb's opposition axis."""
    def pos(n):
        return bone_world(n).translation.copy()

    def r_inv(n):
        return rot(bone_world(n)).inverted()

    s = rot(SOCKET[side].matrix_world)
    n = (s @ Vector((1, 0, 0) if side == "r" else (0, 0, 1))).normalized()  # glTF +Y is Blender +Z
    along = (pos(f"middle_01_{side}") - pos(f"hand_{side}")).normalized()
    bones = []

    def push(name, d, spread, oppose, slot):
        r = r_inv(name)
        bones.append(dict(name=name, hinge=(r @ norm_or(d.cross(n), (1, 0, 0))).normalized(), normal=(r @ n).normalized(),
                          spread=spread, oppose=r @ oppose if oppose.length > 1e-9 else Vector(), slot=slot))

    mid1 = pos(f"middle_01_{side}")
    mid_dir = pos(f"middle_02_{side}") - mid1
    for k, f in enumerate(FINGERS):
        meta = f"{f}_metacarpal_{side}"
        j = [f"{f}_0{i}_{side}" for i in (1, 2, 3)]
        heads = [pos(x) for x in j]
        push(meta, heads[0] - pos(meta), 0.0, Vector(), ("cup", (0.0, 0.3, 0.7, 1.0)[k]))
        d1 = heads[1] - heads[0]
        a = d1 - n * d1.dot(n)
        b = mid_dir - n * mid_dir.dot(n)
        a = a.normalized() if a.length > 1e-9 else Vector()
        b = b.normalized() if b.length > 1e-9 else Vector()
        spread = math.atan2(a.cross(b).dot(n), a.dot(b))
        push(j[0], d1, spread, Vector(), ("finger", k, 0))
        push(j[1], heads[2] - heads[1], 0.0, Vector(), ("finger", k, 1))
        push(j[2], heads[2] - heads[1], 0.0, Vector(), ("finger", k, 2))
    t = [f"thumb_0{i}_{side}" for i in (1, 2, 3)]
    th = [pos(x) for x in t]
    t1 = th[1] - th[0]
    flat = t1 - along * t1.dot(along)
    sign = 1.0 if flat.cross(n).dot(along) >= 0.0 else -1.0
    push(t[0], t1, 0.0, along * sign, ("thumb", 0))
    push(t[1], th[2] - th[1], 0.0, Vector(), ("thumb", 1))
    push(t[2], th[2] - th[1], 0.0, Vector(), ("thumb", 2))
    return bones


def pose_fingers(bones, p):
    """rain_ik::HandRig::posed at weight 1: each bone's turn from its rest, in its own frame."""
    for b in bones:
        slot = b["slot"]
        if slot[0] == "cup":
            turn = axis_angle(b["hinge"], math.radians(p["cup"]) * slot[1])
        elif slot[0] == "finger":
            _, f, j = slot
            curl = math.radians(p[FINGERS[f]][j])
            close = axis_angle(b["normal"], b["spread"] * p["together"]) if j == 0 else Quaternion()
            turn = close @ axis_angle(b["hinge"], curl)
        else:
            j, th = slot[1], p["thumb"]
            if j == 0:
                turn = axis_angle(b["oppose"], math.radians(th[0])) @ axis_angle(b["hinge"], math.radians(th[1]))
            else:
                turn = axis_angle(b["hinge"], math.radians(th[2] if j == 1 else th[3]))
        RIG.pose.bones[b["name"]].rotation_quaternion = turn.normalized()
    update()


HAND_RIGS = {s: hand_rig(s) for s in ("r", "l")}

if A.probe:  # where single finger turns move the tips, from the rest pose (a check of the axes)
    for side in ("r", "l"):
        n = (rot(SOCKET[side].matrix_world) @ Vector((1, 0, 0) if side == "r" else (0, 0, 1))).normalized()
        along = (bone_world(f"middle_01_{side}").translation - bone_world(f"hand_{side}").translation).normalized()

        def tips():
            return {f: (RIG.matrix_world @ RIG.pose.bones[f"{f}_03_{side}"].tail) for f in ("thumb", "index")}

        rest_rig()
        t0 = tips()
        zero = dict(index=(0, 0, 0), middle=(0, 0, 0), ring=(0, 0, 0), pinky=(0, 0, 0), thumb=(0, 0, 0, 0), cup=0,
                    together=0)
        for label, change in (("oppose 60", dict(thumb=(60, 0, 0, 0))), ("thumb base 40", dict(thumb=(0, 40, 0, 0))),
                              ("thumb joints 40", dict(thumb=(0, 0, 40, 40))), ("index 40", dict(index=(40, 0, 0)))):
            rest_rig()
            pose_fingers(HAND_RIGS[side], {**zero, **change})
            t1 = tips()
            f = "index" if "index" in label else "thumb"
            d = t1[f] - t0[f]
            side_axis = n.cross(along)
            print(f"[probe] {side} {label:16s} tip moves {d.length * 1000:5.1f} mm: toward palm {d.dot(n) * 1000:6.1f}, "
                  f"along hand {d.dot(along) * 1000:6.1f}, across {d.dot(side_axis) * 1000:6.1f}", flush=True)
    sys.exit(0)

# ------------------------------------------------------------------------------------------------ IK


def solve(shoulder, elbow, wrist, target, pole):
    """rain_ik::Limb::solve."""
    a, b = (elbow - shoulder).length, (wrist - elbow).length
    to = target - shoulder
    direction = norm_or(to, (0, 1, 0))
    d = min(max(to.length, abs(a - b) + 1e-4), a + b - 1e-4)
    cos = min(max((a * a + d * d - b * b) / max(2 * a * d, 1e-6), -1.0), 1.0)
    sin = math.sqrt(max(1 - cos * cos, 0.0))
    side = pole - shoulder
    perp = side - direction * side.dot(direction)
    perp = perp.normalized() if perp.length > 1e-9 else direction.orthogonal().normalized()
    return shoulder + direction * (a * cos) + perp * (a * sin), shoulder + direction * d


def reach(side, target, shoulder, pole_off):
    """fp_arms::pose_fp_arms for one arm: the shoulder comes forward if the hand is too far (shoulder_for), then
    rain_ik::reach puts the hand's socket on `target` (a frame in Blender's world), the elbow toward the pole."""
    up, lo, ha = f"upperarm_{side}", f"lowerarm_{side}", f"hand_{side}"
    mu, ml, mh = bone_world(up), bone_world(lo), bone_world(ha)
    length = (ml.translation - mu.translation).length + (mh.translation - ml.translation).length
    d = target.translation - shoulder
    over = d.length - length * FP["reach"]
    s = shoulder + d.normalized() * over if over > 0 else shoulder
    m = mu.copy()
    m.translation = s
    set_bone_world(up, m)
    mu, ml, mh = bone_world(up), bone_world(lo), bone_world(ha)
    s_rel = mh.inverted() @ SOCKET[side].matrix_world
    want_hand = target @ Matrix.Diagonal((SCALE, SCALE, SCALE, 1.0)) @ s_rel.inverted()
    elbow, wrist = solve(mu.translation, ml.translation, mh.translation, want_hand.translation, s + pole_off)
    turn_u = (ml.translation - mu.translation).rotation_difference(elbow - mu.translation)
    new_u = turn_u @ rot(mu)
    lower_now = turn_u @ (mh.translation - ml.translation)
    turn_l = lower_now.rotation_difference(wrist - elbow)
    new_l = turn_l @ turn_u @ rot(ml)
    r = ROLL[side]
    if r and not A.no_roll:
        # rain_ik::ArmRoll: the elbow is a hinge across the arm's bend (nearly straight, the arc's hinge holds).
        du, dl = (elbow - mu.translation).normalized(), (wrist - elbow).normalized()
        arc = new_u @ r["hinge_u"]
        bend = du.cross(dl)
        t = min(max((bend.length - 0.02) / 0.1, 0.0), 1.0)
        hinge = arc.lerp(norm_or(bend, arc), t)
        new_u = frame_turn(r["along_u"], r["hinge_u"], du, hinge)
        new_l = frame_turn(r["along_l"], r["hinge_l"], dl, hinge)
    # The wrist's twist: how far the hand is turned about the forearm from its rest turn. The forearm rolls its share
    # and its twist bone its own (rain_ik::ArmRoll::wrist_twist and reach).
    lh = new_l.inverted() @ rot(want_hand)
    delta = lh @ r["hand_rest"].inverted()
    axis = r["along_l"]
    twist = 2 * math.atan2(Vector(delta[1:]).dot(axis), delta[0])
    s0, s1 = (0.0, 0.0) if A.no_roll else HANDS["forearm_twist"]
    # the turn nearest the last pose's (what the twist bone carries now), as the game keeps it from frame to frame
    tb = RIG.pose.bones[f"lowerarm_twist_01_{side}"]
    q = tb.rotation_quaternion
    axis_t = r["twist_rest"].inverted() @ axis
    phi = 2 * math.atan2(Vector(q[1:]).dot(axis_t), q[0])
    last = ((phi + math.pi) % (2 * math.pi) - math.pi) / (s1 - s0) if abs(s1 - s0) > 1e-3 else 0.0
    twist += 2 * math.pi * round((last - twist) / (2 * math.pi))
    if abs(twist) > math.pi * 7 / 6:  # past a turn and a sixth it takes the short way back (rain_ik)
        twist -= math.copysign(2 * math.pi, twist)
    new_l = new_l @ axis_angle(axis, twist * s0)
    set_bone_world(up, trs(mu.translation, new_u, SCALE))
    set_bone_world(lo, trs(elbow, new_l, SCALE))
    set_bone_world(ha, trs(wrist, rot(want_hand), SCALE))
    missed = (SOCKET[side].matrix_world.translation - target.translation).length
    tb.rotation_quaternion = axis_angle(r["twist_rest"].inverted() @ axis, twist * (s1 - s0))
    update()
    # the largest turn between neighbouring skin bones along the forearm (elbow, middle, wrist)
    worst = max(abs(twist * s0), abs(twist * (s1 - s0)), abs(twist * (1 - s1)))
    return missed, math.degrees(twist), math.degrees(worst), (s - shoulder).length


def frame_turn(along, hinge, to_along, to_hinge):
    """rain_ik::frame_turn: the turn taking the frame (along, hinge) to (to_along, to_hinge)."""
    def basis(a, h):
        a = a.normalized()
        h = norm_or(h - a * h.dot(a), a.orthogonal())
        return Matrix((a, h, a.cross(h))).transposed()  # columns

    return (basis(to_along, to_hinge) @ basis(along, hinge).transposed()).to_quaternion()


def arm_roll(side):
    """rain_ik::ArmRoll::new, from the rest pose (the elbow bends toward her front)."""
    mu, ml, mh = (bone_world(f"{b}_{side}") for b in ("upperarm", "lowerarm", "hand"))
    du = (ml.translation - mu.translation).normalized()
    dl = (mh.translation - ml.translation).normalized()
    forward = rot(RIG.matrix_world) @ Vector((0, -1, 0))  # she faces -Y in Blender (glTF +Z)
    hinge = du.cross(forward).normalized()
    hinge_l = (hinge - dl * hinge.dot(dl)).normalized()
    ru, rl = rot(mu).inverted(), rot(ml).inverted()
    tw = bone_world(f"lowerarm_twist_01_{side}")
    return dict(along_u=ru @ du, hinge_u=ru @ hinge, along_l=rl @ dl, hinge_l=rl @ hinge_l,
                hand_rest=rl @ rot(mh), twist_rest=rl @ rot(tw))


ROLL = {s: arm_roll(s) for s in ("r", "l")}

# ------------------------------------------------------------------------------------------------ guns

GUN_OBJS = []


def import_glb(rel):
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(GAME / rel))
    new = [o for o in bpy.data.objects if o not in before]
    GUN_OBJS.extend(new)
    return new


def roots(objs):
    s = set(objs)
    return [o for o in objs if o.parent not in s]


def assemble(c):
    """WeaponModels::spawn: the base scene under the gun's root, each part's scene under its socket node."""
    gun = c["gun"]
    root = bpy.data.objects.new("_GunRoot", None)
    scene.collection.objects.link(root)
    GUN_OBJS.append(root)
    base = import_glb(gun["base"])
    for o in roots(base):
        o.parent = root
    by_name = {plain(o.name): o for o in base}
    for pid in c["parts"]:
        part = PARTS[pid]
        sock = by_name.get(f"{gun['prefix']}_SOCKET_{part['socket']}")
        if sock is None:
            continue
        objs = import_glb(part["file"])
        for o in roots(objs):
            o.parent = sock
        if part.get("pose"):
            ex = extras(part["file"])
            for o in objs:
                q = ex.get(plain(o.name), {}).get(f"pose_{part['pose']}_quat_gltf_xyzw")
                if q:
                    o.rotation_mode = "QUATERNION"
                    o.rotation_quaternion = (K.to_3x3() @ Quaternion((q[3], q[0], q[1], q[2])).to_matrix()
                                             @ K_INV.to_3x3()).to_quaternion()
        for o in objs:
            by_name.setdefault(plain(o.name), o)
            if plain(o.name).endswith("_SOCKET_ADS"):
                c["ads_socket"] = (o, extras(part["file"]).get(plain(o.name), {}).get("eye_relief_m", 0.0))
    c["by_name"] = by_name
    return root


def depth(o):
    d = 0
    while o.parent is not None:
        d, o = d + 1, o.parent
    return d


def viewmodel_pose(c, root):
    """weapon_models::first_person_rig: the hip pose, or the aimed pose with the optic's eye point on the camera."""
    gun = c["gun"]
    if c["view"] == "hip":
        h = gun["hip"]
        lean = (Quaternion((0, 1, 0), math.radians(h["yaw"])) @ Quaternion((1, 0, 0), math.radians(h["pitch"]))
                @ Quaternion((0, 0, 1), math.radians(h["roll"])))
        return trs(h["pos"], lean @ FACE)
    root.matrix_world = Matrix.Identity(4)
    update()
    rail = frame_g(c["by_name"][f"{gun['prefix']}_SOCKET_Optic"].matrix_world)
    if "ads_socket" in c:
        o, relief = c["ads_socket"]
        eye = frame_g(o.matrix_world) @ Vector((0, 0, -relief))
    else:
        e = gun["no_optic_eye"]
        eye = rail @ Vector((0, e["height"], -e["behind"]))
    return trs(-(FACE @ eye), FACE)


def clear_gun():
    for o in GUN_OBJS:
        bpy.data.objects.remove(o, do_unlink=True)
    GUN_OBJS.clear()
    bpy.data.orphans_purge(do_recursive=True)


# ------------------------------------------------------------------------------------------------ render setup

W, H = (int(v) for v in A.size.split("x"))
scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
scene.cycles.samples = A.samples
scene.cycles.use_denoising = True
scene.render.resolution_x, scene.render.resolution_y, scene.render.resolution_percentage = W, H, 100
scene.render.image_settings.file_format = "PNG"
scene.render.film_transparent = False
try:
    scene.view_settings.view_transform = "AgX"
except TypeError:
    pass
world = bpy.data.worlds.new("_FpWorld")
world.use_nodes = True
bg = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
bg.inputs[0].default_value = (0.32, 0.35, 0.40, 1.0)
bg.inputs[1].default_value = 0.9
scene.world = world
for name, d, energy in (("_Key", (0.35, 1.0, -0.9), 3.2), ("_Fill", (-0.6, 0.4, 0.3), 0.7)):
    sun = bpy.data.objects.new(name, bpy.data.lights.new(name, "SUN"))
    sun.data.energy = energy
    sun.data.angle = math.radians(8)
    sun.rotation_euler = Vector(d).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(sun)
cam = bpy.data.objects.new("_Cam", bpy.data.cameras.new("_Cam"))
scene.collection.objects.link(cam)
scene.camera = cam
cam.data.sensor_fit = "VERTICAL"
cam.data.clip_start, cam.data.clip_end = 0.005, 50.0
txt_mat = bpy.data.materials.new("_Label")
txt_mat.use_nodes = True
em = txt_mat.node_tree.nodes.new("ShaderNodeEmission")
em.inputs[0].default_value = (1.0, 1.0, 1.0, 1.0)
em.inputs[1].default_value = 3.0
out = next(n for n in txt_mat.node_tree.nodes if n.type == "OUTPUT_MATERIAL")
txt_mat.node_tree.links.new(em.outputs[0], out.inputs[0])
label = bpy.data.objects.new("_LabelText", bpy.data.curves.new("_LabelText", "FONT"))
label.data.materials.append(txt_mat)
label.data.size = 0.0011
scene.collection.objects.link(label)
label.parent = cam
label.location = (-0.0232, 0.0118, -0.02)


def place_camera(name, rt, lt, gun_rot=None):
    """The game's view (the lens at the origin, ahead -Z) or a close-up of a hand."""
    m = re.fullmatch(r"([RL])([+-])([xyz])", name)
    if m:  # a hand seen along one of the gun's axes (+x its left, +y up, +z ahead), the gun's up kept up
        focus = (rt if m[1] == "R" else lt).translation
        axis = Vector([1.0 if c == m[3] else 0.0 for c in "xyz"]) * (1 if m[2] == "+" else -1)
        d = (gun_rot @ (K.to_3x3() @ axis)).normalized()
        up = gun_rot @ (K.to_3x3() @ Vector((0, 1, 0)))
        if abs(d.dot(up.normalized())) > 0.9:
            up = gun_rot @ (K.to_3x3() @ Vector((0, 0, 1)))
        z = d  # the camera looks along -Z: from focus + d back at the focus
        x = up.cross(z).normalized()
        y = z.cross(x)
        cam.matrix_world = Matrix.Translation(focus + d * 0.3) @ Matrix((x, y, z)).transposed().to_4x4()
        cam.data.angle_y = math.radians(34)
        half = 0.02 * math.tan(math.radians(17))
        label.data.size = half * 0.16
        label.location = (-half * 16 / 9 * 0.97, half * 0.87, -0.02)
        return
    if name in ("view", "zv"):  # zv: the game's view, zoomed on its middle
        cam.matrix_world = Matrix.Identity(4)
        cam.rotation_euler = (math.pi / 2, 0, 0)
        fov = VIEWMODEL_FOV if name == "view" else 24.0
        cam.data.angle_y = math.radians(fov)
        half = 0.02 * math.tan(math.radians(fov / 2))
        label.data.size = half * 0.08
        label.location = (-half * 16 / 9 * 0.97, half * 0.87, -0.02)
        return
    focus = (lt if name in ("left", "under", "front", "zl") else rt).translation
    if name in ("zl", "zr"):  # the player's own view of a hand, zoomed in
        cam.matrix_world = focus.to_track_quat("-Z", "Z").to_matrix().to_4x4()
        cam.data.angle_y = math.radians(22)
        half = 0.02 * math.tan(math.radians(11))
        label.data.size = half * 0.16
        label.location = (-half * 16 / 9 * 0.97, half * 0.87, -0.02)
        return
    off = {"left": (-0.36, 0.04, 0.04), "right": (0.36, 0.04, 0.08), "under": (0.05, -0.36, 0.08),
           "front": (-0.08, -0.12, -0.34), "rfront": (0.06, -0.08, -0.3)}[name]
    at = focus + point_b(off)
    cam.matrix_world = Matrix.Translation(at) @ (focus - at).to_track_quat("-Z", "Z").to_matrix().to_4x4()
    cam.data.angle_y = math.radians(36)
    half = 0.02 * math.tan(math.radians(18))
    label.data.size = half * 0.16
    label.location = (-half * 16 / 9 * 0.97, half * 0.87, -0.02)


# ------------------------------------------------------------------------------------------------ run

frames_dir = rc.WORK / "fp_frames"
frames_dir.mkdir(parents=True, exist_ok=True)
for p in frames_dir.glob("*.png"):
    p.unlink()
CAMS = A.cams.split(",")
done, rows, report = {}, [], []
def hold(c, root):
    """Both hands onto the gun where it is now (fp_arms::pose_fp_arms)."""
    lefts = [o for o in GUN_OBJS if re.search(r"_SOCKET_LeftHand$", plain(o.name))]
    support = max(lefts, key=depth)
    kinds = (kind_of(HANDS["right"], HANDS["default_right"], c["gun"]["prefix"]),
             kind_of(HANDS["support"], HANDS["default_support"], plain(support.name)))
    grip_r, grip_l = grip(kinds[0], True), grip(kinds[1], False)
    right_t = root.matrix_world @ frame_b(grip_place(grip_r))
    left_t = support.matrix_world @ frame_b(grip_place(grip_l))
    res_r = reach("r", right_t, point_b(FP["shoulder_r"]), point_b(FP["pole_r"]))
    res_l = reach("l", left_t, point_b(FP["shoulder_l"]), point_b(FP["pole_l"]))
    return res_r, res_l, kinds, grip_r, grip_l, right_t, left_t


for i, c in enumerate(combos()):
    clear_gun()
    rest_rig()
    root = assemble(c)
    poses = [viewmodel_pose(c, root)]
    if c["view"] != "hip":  # aimed: raised from the hip pose in steps, as the game blends the gun up
        hip, ads = viewmodel_pose(dict(c, view="hip"), root), poses[0]
        (th, qh, _), (ta, qa, _) = hip.decompose(), ads.decompose()
        poses = [trs(th.lerp(ta, k / 8), qh.slerp(qa, k / 8)) for k in range(9)]
    for vm in poses:
        root.matrix_world = frame_b(vm)
        update()
        res_r, res_l, kinds, grip_r, grip_l, right_t, left_t = hold(c, root)
    if not A.rest_fingers:
        pose_fingers(HAND_RIGS["r"], HANDS["poses"][grip_r["pose"]])
        pose_fingers(HAND_RIGS["l"], HANDS["poses"][grip_l["pose"]])
    for o in GUN_OBJS:
        o.hide_render = A.hide_gun
    line = " | ".join(
        f"{side} {kind:9s} missed {m * 1000:4.1f} mm twist {tw:6.1f} (worst joint {wr:5.1f}) shoulder +{sh * 100:4.1f} cm"
        for side, kind, (m, tw, wr, sh) in (("R", kinds[0], res_r), ("L", kinds[1], res_l)))
    line = f"{c['label']:40s} {line}"
    print("[fp]", line, flush=True)
    report.append(line)
    for name in CAMS:
        place_camera(name, right_t, left_t, root.matrix_world.to_3x3().normalized())
        label.data.body = f"{c['label']}   R:{kinds[0]}  L:{kinds[1]}" + (f"   [{name}]" if name != "view" else "")
        path = frames_dir / f"{i:03d}_{name}.png"
        scene.render.filepath = str(path)
        bpy.ops.render.render(write_still=True)
        done.setdefault(c["view"], []).append((c, path))
        rows.append((c, name, path))


def sheet(name, rows, cols):
    """The frames in rows (lists of paths), saved as `renders/fp_hands_<name>.jpg`."""
    import numpy as np

    buf = np.full((H * len(rows), W * cols, 4), 0.08, dtype=np.float32)
    buf[..., 3] = 1.0
    for r, row in enumerate(rows):
        for col, p in enumerate(row):
            im = bpy.data.images.load(str(p), check_existing=False)
            px = np.empty(W * H * 4, dtype=np.float32)
            im.pixels.foreach_get(px)
            y0 = (len(rows) - 1 - r) * H
            buf[y0:y0 + H, col * W:(col + 1) * W] = px.reshape(H, W, 4)
            bpy.data.images.remove(im)
    img = bpy.data.images.new("_sheet", W * cols, H * len(rows), alpha=False)
    img.pixels.foreach_set(buf.ravel())
    # The review sheets go in renders/; a tagged run (a trial) in _work/review/.
    out_path = (rc.WORK / "review" if A.tag else rc.RENDERS) / f"fp_hands_{name}{A.tag}.jpg"
    out_path.parent.mkdir(parents=True, exist_ok=True)
    img.file_format = "JPEG"
    img.filepath_raw = str(out_path)
    img.save(filepath=str(out_path), quality=88)
    bpy.data.images.remove(img)
    print("[fp] sheet", out_path, flush=True)


if CAMS == ["view"]:
    for view, items in done.items():  # one row per gun, its grips across
        grid = []
        for gun in MODELS["guns"]:
            row = [p for c, p in items if c["gun"] is gun]
            grid += [row[k:k + A.cols] for k in range(0, len(row), A.cols)]
        sheet(view, grid, A.cols)
else:  # one row per gun and grip, the cameras across
    combos_done = list({id(c): c for c, _, _ in rows}.values())
    cols = min(len(CAMS), A.cols)
    grid = []
    for c in combos_done:
        row = [p for c2, _, p in rows if c2 is c]
        grid += [row[k:k + cols] for k in range(0, len(row), cols)]
    sheet("detail_" + A.views.replace(",", "_"), grid, cols)
(rc.WORK / f"fp_report{A.tag}.txt").write_text("\n".join(report) + "\n", encoding="utf-8")
print("[fp] done", flush=True)
