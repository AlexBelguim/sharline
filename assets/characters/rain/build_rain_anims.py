"""Rain for the game, stage 2: Quaternius UAL clips retargeted onto her skeleton, rifle-hold arms, the game export
and the review renders.

    blender -b --factory-startup -P assets/characters/rain/build_rain_anims.py -- [--no-render]

Reads `_work/rain_base.blend` (build_rain.py) and the UAL Standard GLB (CC0, its SOURCE.md); writes
`rain.blend`, `game/assets/characters/rain/rain.glb` and `renders/`. The GLB is only imported as data.

Retargeting, per frame, in world space: the torso bones (pelvis, spine, neck, head) take the source bone's turn
from its rest (her own spine curve stays); every limb, hand, finger and foot bone points where the source bone
points (its rest direction is first aligned to the source's, so her T-pose and the mannequin's agree), twisting as
the source twists. The pelvis moves as the source's, scaled by leg length; each clip is lifted so its lowest foot
stands where her rest foot stands. Twist, metacarpal, hair and scarf bones follow their parents.

The free UAL pack has no rifle clips, so a rifle hold is solved once with IK (right hand on the grip, left hand
under the handguard, the gun along the view at chest height; a lowered "port" hold for the sprint) and laid over
the arms of the locomotion clips; the reload is authored the same way (IK keys: the gun cants, the left hand
goes to the magazine, a hip pouch and back). Backward clips are the forward cycles played backwards; strafing turns the
legs to the move direction in the game (no strafe clips in the free pack). Each loop's own speed comes from the
pack's root-motion copy, scaled by leg length; it goes to `_work/clips.json` and `game/assets/data/player_anim.ron`
(the game plays a loop at run speed / its speed, so the planted foot stays put).
"""
import json
import math
import os
import sys
import time
from pathlib import Path

import bpy
from mathutils import Matrix, Quaternion, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rain_common as rc  # noqa: E402

ARGS = rc.args()
FPS = 30
T0 = time.time()


def log(*a):
    print(f"[anims {time.time() - T0:7.1f}s]", *a, flush=True)


bpy.ops.wm.open_mainfile(filepath=str(rc.WORK / "rain_base.blend"))
scene = bpy.context.scene
scene.render.fps = FPS
scene.render.fps_base = 1.0
rig = bpy.data.objects["RAIN_Rig"]
lod0 = bpy.data.objects["RAIN_LOD0"]
lod1 = bpy.data.objects["RAIN_LOD1"]
SOCK_REST = {n: bpy.data.objects[n].matrix_world.copy() for n in rc.SOCKETS}

LOOPS_RM = ("Walk_Loop", "Jog_Fwd_Loop", "Sprint_Loop", "Crouch_Fwd_Loop")


def root_motion_speeds():
    """Each loop's own speed (m/s, mannequin size) from the pack's root-motion copy: how far its root travels
    over one cycle."""
    objs0, acts0 = set(bpy.data.objects), set(bpy.data.actions)
    bpy.ops.import_scene.gltf(filepath=str(rc.source(rc.UAL_GLB.replace("UAL1_Standard.glb",
                                                                         "UAL1_Standard_RM.glb"))))
    objs = [o for o in bpy.data.objects if o not in objs0]
    acts = {a.name: a for a in bpy.data.actions if a not in acts0}
    arm = next(o for o in objs if o.type == "ARMATURE")
    if arm.animation_data:
        for t in list(arm.animation_data.nla_tracks):
            arm.animation_data.nla_tracks.remove(t)
    out = {}
    for name in LOOPS_RM:
        act = acts[name]
        arm.animation_data.action = act
        if arm.animation_data.action_slot is None and len(act.slots):
            arm.animation_data.action_slot = act.slots[0]
        f0, f1 = (int(round(x)) for x in act.frame_range)
        pos = []
        for f in (f0, f1):
            scene.frame_set(f)
            pos.append((arm.matrix_world @ arm.pose.bones["root"].matrix).translation.copy())
        d = pos[1] - pos[0]
        out[name] = Vector((d.x, d.y)).length / ((f1 - f0) / FPS)
    arm.animation_data.action = None
    for o in objs:
        bpy.data.objects.remove(o, do_unlink=True)
    for a in acts.values():
        bpy.data.actions.remove(a)
    return out


RM_SPEEDS = root_motion_speeds()
objs_before, acts_before = set(bpy.data.objects), set(bpy.data.actions)
bpy.ops.import_scene.gltf(filepath=str(rc.source(rc.UAL_GLB)))
UAL_OBJS = [o for o in bpy.data.objects if o not in objs_before]
UAL_ACTS = {a.name: a for a in bpy.data.actions if a not in acts_before}
src = next(o for o in UAL_OBJS if o.type == "ARMATURE")
for o in UAL_OBJS:
    o.hide_render = True
if src.animation_data:
    for t in list(src.animation_data.nla_tracks):
        src.animation_data.nla_tracks.remove(t)
else:
    src.animation_data_create()
log("UAL:", len(UAL_ACTS), "clips", {k: tuple(round(x, 2) for x in a.frame_range) for k, a in UAL_ACTS.items()
                                     if k in ("Idle_Loop", "Walk_Loop", "Jog_Fwd_Loop", "Sprint_Loop")})

ORDER = [n for n, _, _ in rc.BONES]
PARENT = {n: p for n, p, _ in rc.BONES}
REST = {b.name: b.matrix_local.copy() for b in rig.data.bones}
REST_REL = {n: (REST[p].inverted() @ REST[n]) if p else REST[n] for n, p in PARENT.items()}
SRC_MW = src.matrix_world.copy()
SREST = {b.name: SRC_MW @ b.matrix_local for b in src.data.bones}
DIRECT = {"pelvis", "spine_01", "spine_02", "spine_03", "neck_01", "head"}


def source_of(n):
    if n == "root" or "twist" in n or "metacarpal" in n or n.startswith(("hair_", "scarf_")):
        return None
    s = "Head" if n == "head" else n
    return s if s in src.data.bones else None


SRC_OF = {n: source_of(n) for n in ORDER}
ALIGN = {}
for n, s in SRC_OF.items():
    if s and n not in DIRECT:
        yt = REST[n].col[1].to_3d().normalized()
        ys = SREST[s].col[1].to_3d().normalized()
        ALIGN[n] = yt.rotation_difference(ys).to_matrix()
log("mapped bones:", sum(1 for s in SRC_OF.values() if s), "of", len(ORDER),
    "unmapped:", [n for n, s in SRC_OF.items() if not s])


def leg(rest, thigh, foot):
    return rest[thigh].translation.z - rest[foot].translation.z


K = leg(REST, "thigh_l", "foot_l") / leg(SREST, "thigh_l", "foot_l")
log(f"leg ratio {K:.3f}; root-motion speeds (mannequin)", {k: round(v, 3) for k, v in RM_SPEEDS.items()})
I3 = Matrix.Identity(3)
# How much of its rest attitude each ponytail bone keeps (see retarget).
PONYTAIL = {"hair_ponytail_01": 0.45, "hair_ponytail_02": 0.35, "hair_ponytail_03": 0.25, "hair_ponytail_04": 0.2}


def set_source(action):
    ad = src.animation_data
    ad.action = action
    if ad.action_slot is None and len(action.slots):
        ad.action_slot = action.slots[0]


def sample(frame):
    f = math.floor(frame)
    scene.frame_set(int(f), subframe=frame - f)
    return {pb.name: SRC_MW @ pb.matrix for pb in src.pose.bones}


def retarget(sw, lift=0.0, tweak=None):
    """World matrices and local (basis) matrices of every game bone for one source pose."""
    world, basis = {}, {}
    for n in ORDER:
        p = PARENT[n]
        base = world[p] @ REST_REL[n] if p else REST[n].copy()
        s = SRC_OF[n]
        if s:
            R = sw[s].to_3x3().normalized() @ SREST[s].to_3x3().normalized().inverted() @ ALIGN.get(n, I3) \
                @ REST[n].to_3x3().normalized()
            M = R.to_4x4()
            M.translation = base.translation
            if n == "pelvis":
                M.translation = REST[n].translation + (sw[s].translation - SREST[s].translation) * K \
                    + Vector((0, 0, lift))
        else:
            M = base
        if n in PONYTAIL:
            # Her ponytail is stiff hair, not a chain to swing: it keeps part of its rest attitude in the clip's
            # frame, so a bowed head does not flick it up (and lying down it lies along the floor).
            q = M.to_quaternion().slerp(REST[n].to_quaternion(), PONYTAIL[n])
            h = M.translation.copy()
            M = q.to_matrix().to_4x4()
            M.translation = h
        if tweak and n in tweak:
            h = M.translation.copy()
            M = Matrix.Translation(h) @ tweak[n].to_4x4() @ Matrix.Translation(-h) @ M
        world[n] = M
        basis[n] = REST_REL[n].inverted() @ (world[p] if p else Matrix.Identity(4)).inverted() @ M
    return world, basis


FEET = ("foot_l", "foot_r", "ball_l", "ball_r")


def sink(world):
    """How far below her rest standing height the lowest foot point is (negative: below)."""
    return min(world[f].translation.z - REST[f].translation.z for f in FEET)


def pose_rig(basis):
    for n, m in basis.items():
        pb = rig.pose.bones[n]
        pb.rotation_mode = "QUATERNION"
        pb.rotation_quaternion = m.to_quaternion()
        pb.location = m.translation
    bpy.context.view_layer.update()


def clear_pose():
    for pb in rig.pose.bones:
        pb.rotation_quaternion = (1, 0, 0, 0)
        pb.location = (0, 0, 0)
    bpy.context.view_layer.update()


# --------------------------------------------------------------------------------------------- rifle hold
def first_pose(name, frame=None):
    act = UAL_ACTS[name]
    set_source(act)
    return sample(act.frame_range[0] if frame is None else frame)


ref_world, ref_basis = retarget(first_pose("Idle_Loop"))
grip_world, grip_basis = retarget(first_pose("Pistol_Idle_Loop"))
FINGERS = [n for n in ORDER if n.startswith(("index_", "middle_", "ring_", "pinky_", "thumb_"))
           and "metacarpal" not in n]
ARM = [f"{b}_{s}" for s in "lr" for b in ("upperarm", "upperarm_twist_01", "lowerarm", "lowerarm_twist_01",
                                          "hand")]


def gun_frame(F, U, P):
    F = F.normalized()
    U = (U - F * U.dot(F)).normalized()
    X = (-F).cross(U)
    m = Matrix((X, -F, U)).transposed().to_4x4()
    m.translation = P
    return m


def arm_len(s):
    return ((REST[f"lowerarm_{s}"].translation - REST[f"upperarm_{s}"].translation).length
            + (REST[f"hand_{s}"].translation - REST[f"lowerarm_{s}"].translation).length)


K_R = REST["hand_r"].inverted() @ SOCK_REST["RAIN_SOCKET_HandR"]
K_L = REST["hand_l"].inverted() @ SOCK_REST["RAIN_SOCKET_HandL"]


def solve_arms(G, G_l):
    """Arm locals (both arms, IK in the reference pose) with the right hand's socket on frame G and the left
    hand's on G_l (world). Returns the locals and how far each wrist misses its target."""
    pose_rig(ref_basis)
    targets = {"r": G @ K_R.inverted(), "l": G_l @ K_L.inverted()}
    made = []
    for s, tgt in targets.items():
        e = bpy.data.objects.new(f"_ik_{s}", None)
        scene.collection.objects.link(e)
        e.matrix_world = tgt
        sh = ref_world[f"upperarm_{s}"].translation
        side = -1 if s == "r" else 1
        pole = bpy.data.objects.new(f"_pole_{s}", None)
        scene.collection.objects.link(pole)
        pole.location = sh + Vector((side * 0.30, 0.10, -0.45))
        made += [e, pole]
        ik = rig.pose.bones[f"lowerarm_{s}"].constraints.new("IK")
        ik.target, ik.pole_target, ik.chain_count = e, pole, 2
        cr = rig.pose.bones[f"hand_{s}"].constraints.new("COPY_ROTATION")
        cr.target = e
        best = None
        for a in (-180, -90, 0, 90):
            ik.pole_angle = math.radians(a)
            bpy.context.view_layer.update()
            d = (rig.pose.bones[f"lowerarm_{s}"].head - pole.location).length
            if best is None or d < best[0]:
                best = (d, a)
        ik.pole_angle = math.radians(best[1])
    bpy.context.view_layer.update()
    out = {}
    for n in ARM:
        pm = rig.pose.bones[PARENT[n]].matrix
        out[n] = REST_REL[n].inverted() @ pm.inverted() @ rig.pose.bones[n].matrix
    miss = {s: round((rig.pose.bones[f"hand_{s}"].head - targets[s].translation).length, 4) for s in "lr"}
    for n in ("lowerarm_l", "lowerarm_r", "hand_l", "hand_r"):
        for c in list(rig.pose.bones[n].constraints):
            rig.pose.bones[n].constraints.remove(c)
    for e in made:
        bpy.data.objects.remove(e)
    clear_pose()
    for n in FINGERS:
        out[n] = grip_basis[n]
    return out, miss


def reachable(G_l, s="l"):
    wrist = (G_l @ (K_L if s == "l" else K_R).inverted()).translation
    return (wrist - ref_world[f"upperarm_{s}"].translation).length <= 0.96 * arm_len(s)


def solve_hold(name, G, reach_fwd, reach_up=0.03):
    """A two-handed hold: the right hand's socket on the grip frame G, the left hand under the handguard
    `reach_fwd` ahead (pulled back until her arm reaches)."""
    fwd = reach_fwd
    while not reachable(G @ Matrix.Translation((0.0, -fwd, reach_up))) and fwd > 0.08:
        fwd -= 0.01
    out, miss = solve_arms(G, G @ Matrix.Translation((0.0, -fwd, reach_up)))
    log(f"hold {name}: handguard {fwd:.2f} m ahead of the grip, wrist misses {miss}")
    return out, fwd


sh_r = ref_world["upperarm_r"].translation
G_READY = gun_frame(Vector((0, -1, 0)), Vector((0, 0, 1)), sh_r + Vector((0.05, -0.20, -0.13)))
G_PORT = gun_frame(Vector((0.346, -0.742, -0.574)), Vector((0.25, 0.0, 1.0)), sh_r + Vector((0.03, -0.12, -0.30)))
HOLDS = {}
HOLDS["ready"], READY_FWD = solve_hold("ready", G_READY, 0.26)
HOLDS["port"], _ = solve_hold("port", G_PORT, 0.22)


def rot(axis, deg):
    return Matrix.Rotation(math.radians(deg), 4, axis)


# A rifle reload (the free pack's is a pistol's): the gun cants and dips, the left hand goes from the handguard
# to the magazine, down to a pouch at the left hip, back to the magazine and up to the handguard.
G_CANT = G_READY @ Matrix.Translation((0.0, 0.03, 0.03)) @ rot("Y", 28) @ rot("X", -10)
MAG = Matrix.Translation((0.0, -0.06, -0.13))
hip = ref_world["thigh_l"].translation
POUCH = gun_frame(Vector((0.1, -0.35, -1.0)), Vector((-1.0, 0.0, 0.0)), hip + Vector((0.07, -0.08, -0.06)))
RELOAD_KEYS = [
    (0.0, G_READY, G_READY @ Matrix.Translation((0.0, -READY_FWD, 0.03))),
    (0.18, G_CANT, G_CANT @ MAG),
    (0.42, G_CANT, POUCH),
    (0.66, G_CANT, G_CANT @ MAG),
    (0.8, G_CANT, G_CANT @ MAG @ Matrix.Translation((0.0, 0.0, 0.05))),
    (1.0, G_READY, G_READY @ Matrix.Translation((0.0, -READY_FWD, 0.03))),
]
RELOAD_POSES = []
for t, g, gl in RELOAD_KEYS:
    arms, miss = solve_arms(g, gl)
    RELOAD_POSES.append((t, arms))
    log(f"reload key {t:.2f}: wrist misses {miss}")


def reload_arms(u):
    """The reload's arm locals at u (0..1), eased between its keys."""
    for (t0, a0), (t1, a1) in zip(RELOAD_POSES, RELOAD_POSES[1:]):
        if u <= t1:
            x = (u - t0) / max(t1 - t0, 1e-6)
            x = x * x * (3 - 2 * x)
            return {n: a0[n].to_quaternion().slerp(a1[n].to_quaternion(), x).to_matrix().to_4x4() for n in a0}
    return dict(RELOAD_POSES[-1][1])


RELOAD_S = 1.8


# --------------------------------------------------------------------------------------------- clips
def rx(deg):
    return Matrix.Rotation(math.radians(deg), 3, "X")


# (game clip, UAL clip, hold, how). how: loop | loop_reverse | once | takeoff | pose
CLIPS = [
    ("Idle", "Idle_Loop", "ready", "loop"),
    ("Walk_F", "Walk_Loop", "ready", "loop"),
    ("Walk_B", "Walk_Loop", "ready", "loop_reverse"),
    ("Jog_F", "Jog_Fwd_Loop", "ready", "loop"),
    ("Jog_B", "Jog_Fwd_Loop", "ready", "loop_reverse"),
    ("Sprint_F", "Sprint_Loop", "port", "loop"),
    ("Crouch_Idle", "Crouch_Idle_Loop", "ready", "loop"),
    ("Crouch_F", "Crouch_Fwd_Loop", "ready", "loop"),
    ("Crouch_B", "Crouch_Fwd_Loop", "ready", "loop_reverse"),
    ("Jump_Start", "Jump_Start", "ready", "takeoff"),
    ("Fall", "Jump_Loop", "ready", "loop"),
    ("Land", "Jump_Land", "ready", "once"),
    ("Slide", "Crouch_Idle_Loop", "ready", "pose"),
    ("Death", "Death01", None, "once"),
    ("Reload", "Idle_Loop", "reload", "reload"),
    ("Hit", "Hit_Chest", "ready", "once"),
]
SLIDE_TWEAK = {"spine_01": rx(-16), "thigh_r": rx(-30), "calf_r": rx(22)}
SLIDE_LIFT = -0.06
LOCOMOTION = {"Walk_F", "Walk_B", "Jog_F", "Jog_B", "Sprint_F", "Crouch_F", "Crouch_B"}
GROUNDED = LOCOMOTION | {"Idle", "Crouch_Idle", "Slide", "Reload", "Hit"}


# The pack's crouch is a deep squat (head about 0.75 m up); the game crouches to a 1.25 m capsule with the eyes at
# 1.1 m. Her crouch clips are blended this far toward the standing ones (same phase), which raises her head to where
# the crouched hitboxes and the crouched camera are (`hitboxes.ron`).
BLEND = {"Crouch_Idle": ("Idle_Loop", 0.2), "Crouch_F": ("Walk_Loop", 0.2), "Crouch_B": ("Walk_Loop", 0.2)}


def fk(basis):
    """World matrices of every bone from local (basis) matrices."""
    world = {}
    for n in ORDER:
        p = PARENT[n]
        world[n] = (world[p] if p else Matrix.Identity(4)) @ REST_REL[n] @ basis[n]
    return world


def mix(a, b, w):
    out = {}
    for n in a:
        m = a[n].to_quaternion().slerp(b[n].to_quaternion(), w).to_matrix().to_4x4()
        m.translation = a[n].translation.lerp(b[n].translation, w)
        out[n] = m
    return out


def lifted(basis, lift):
    """The pose raised `lift` m (the pelvis moves; the root stays on the ground)."""
    out = dict(basis)
    w = REST["root"] @ REST_REL["pelvis"] @ basis["pelvis"]
    w = Matrix.Translation((0.0, 0.0, lift)) @ w
    out["pelvis"] = REST_REL["pelvis"].inverted() @ REST["root"].inverted() @ w
    return out


def cycle_samples(name, n, reverse, offset=0.0):
    """`n` samples of a loop over one cycle (its own length), starting `offset` of the way in."""
    act = UAL_ACTS[name]
    set_source(act)
    f0, f1 = act.frame_range
    out = []
    for i in range(n):
        u = i / (n - 1)
        u = ((1.0 - u) if reverse else u) + offset
        u = u - math.floor(u) if u > 1.0 else u
        out.append(sample(f0 + u * (f1 - f0)))
    return out


def foot_track(bases):
    out = []
    for b in bases:
        w = fk(b)
        out.append(w["foot_l"].translation.y - w["foot_r"].translation.y)
    return out


CLIP_DATA = {}
INFO = {}
for game, ual, hold, how in CLIPS:
    act = UAL_ACTS[ual]
    set_source(act)
    f0, f1 = (int(round(x)) for x in act.frame_range)
    frames = list(range(f0, f1 + 1))
    if how == "loop_reverse":
        frames.reverse()
    if how == "pose":
        frames = [f0, f0]
    samples = [sample(f) for f in frames]
    tweak = SLIDE_TWEAK if how == "pose" else None
    bases = [retarget(sw, tweak=tweak)[1] for sw in samples]
    speed = RM_SPEEDS.get(ual, 0.0) * K
    blend = BLEND.get(game)
    if blend:
        other, w = blend
        n = len(bases)
        mine = foot_track(bases)
        # line the other loop's cycle up with this one's (the same foot forward at the same time)
        best = None
        for off in (0.0, 0.25, 0.5, 0.75):
            theirs = foot_track([retarget(sw)[1] for sw in cycle_samples(other, n, how == "loop_reverse", off)])
            err = sum((a - b) ** 2 for a, b in zip(mine, theirs))
            if best is None or err < best[0]:
                best = (err, off)
        others = [retarget(sw)[1] for sw in cycle_samples(other, n, how == "loop_reverse", best[1])]
        bases = [mix(a, b, w) for a, b in zip(bases, others)]
        if ual in RM_SPEEDS and other in RM_SPEEDS:
            ta = act.frame_range[1] - act.frame_range[0]
            tb = UAL_ACTS[other].frame_range[1] - UAL_ACTS[other].frame_range[0]
            speed = ((1 - w) * RM_SPEEDS[ual] * ta + w * RM_SPEEDS[other] * tb) / ta * K
        log(f"{game}: blended {w:.0%} toward {other} (cycle offset {best[1]})")
    worlds = [fk(b) for b in bases]
    if how == "takeoff":
        up = next((i for i, wd in enumerate(worlds) if sink(wd) > 0.04), len(worlds) - 1)
        start = max(0, up - 4)
        bases, worlds = bases[start:], worlds[start:]
    lift = -min(sink(wd) for wd in worlds) if game in GROUNDED else 0.0
    if how == "pose":
        lift += SLIDE_LIFT
    if how == "reload":
        n = int(round(RELOAD_S * FPS)) + 1
        bases = [bases[i % len(bases)] for i in range(n)]
    keys = []
    for i, b in enumerate(bases):
        b = lifted(b, lift)
        if hold == "reload":
            b.update(reload_arms(i / (len(bases) - 1)))
            b.update({n: HOLDS["ready"][n] for n in FINGERS})
        elif hold:
            b.update(HOLDS[hold])
        keys.append(b)
    speed = round(speed, 3) if game in LOCOMOTION and speed else None
    CLIP_DATA[game] = keys
    w0 = fk(keys[0])
    INFO[game] = dict(source=ual, blend=blend, frames=len(keys), seconds=round((len(keys) - 1) / FPS, 3),
                      lift=round(lift, 3), speed_mps=speed, loop=how in ("loop", "loop_reverse", "pose"), hold=hold,
                      # for the hitbox check: where her head and hips are in the clip's first frame
                      head_z=round(w0["head"].translation.z, 3), neck_z=round(w0["neck_01"].translation.z, 3),
                      pelvis_z=round(w0["pelvis"].translation.z, 3))
    log(f"{game:12s} <- {ual:18s} {len(keys):3d} frames lift {lift:+.3f} speed {speed} head {INFO[game]['head_z']}")


# --------------------------------------------------------------------------------------------- actions
def write_action(name, keys):
    act = bpy.data.actions.new(name)
    act.use_fake_user = True
    slot = act.slots.new(id_type="OBJECT", name="RAIN_Rig")
    strip = act.layers.new("Layer").strips.new(type="KEYFRAME")
    cb = strip.channelbag(slot, ensure=True)
    n = len(keys)
    for bone in ORDER:
        qs = []
        for b in keys:
            q = b[bone].to_quaternion()
            if qs and qs[-1].dot(q) < 0:
                q.negate()
            qs.append(q)
        channels = [("rotation_quaternion", [list(q) for q in qs])]
        if bone == "pelvis":
            channels.append(("location", [list(b[bone].translation) for b in keys]))
        for prop, vals in channels:
            for i in range(len(vals[0])):
                fc = cb.fcurves.new(f'pose.bones["{bone}"].{prop}', index=i, group_name=bone)
                fc.keyframe_points.add(n)
                fc.keyframe_points.foreach_set("co", [x for f in range(n) for x in (float(f), vals[f][i])])
                for kp in fc.keyframe_points:
                    kp.interpolation = "LINEAR"
                fc.update()
    return act, slot


for a in UAL_ACTS.values():
    a.use_fake_user = False
rig.animation_data_create()
for t in list(rig.animation_data.nla_tracks):
    rig.animation_data.nla_tracks.remove(t)
ACTIONS = {}
for game, keys in CLIP_DATA.items():
    act, slot = write_action(game, keys)
    tr = rig.animation_data.nla_tracks.new()
    tr.name = game
    st = tr.strips.new(game, 0, act)
    try:
        st.action_slot = slot
    except Exception:
        pass
    tr.mute = True
    ACTIONS[game] = act
rig.animation_data.action = None
log("actions written:", len(ACTIONS))

# The UAL import goes before the export (its actions share bone names with ours).
src.animation_data.action = None
for o in UAL_OBJS:
    bpy.data.objects.remove(o, do_unlink=True)
for a in UAL_ACTS.values():
    bpy.data.actions.remove(a)
for game, act in ACTIONS.items():
    act.name = game  # free now that the pack's own clip of the same name is gone (Jump_Start)
for m in [m for m in bpy.data.meshes if m.users == 0]:
    bpy.data.meshes.remove(m)
for m in [m for m in bpy.data.materials if m.users == 0]:
    bpy.data.materials.remove(m)
for a in [a for a in bpy.data.armatures if a.users == 0]:
    bpy.data.armatures.remove(a)

# --------------------------------------------------------------------------------------------- export
clear_pose()
lod1.hide_set(False)
lod1.hide_render = False
export = [rig, lod0, lod1] + [bpy.data.objects[n] for n in rc.SOCKETS]
for o in bpy.context.view_layer.objects:
    o.select_set(o in export)
bpy.context.view_layer.objects.active = rig
rc.GAME_GLB.parent.mkdir(parents=True, exist_ok=True)
props = {p.identifier for p in bpy.ops.export_scene.gltf.get_rna_type().properties}
want = dict(
    filepath=str(rc.GAME_GLB), export_format="GLB", use_selection=True, export_yup=True, export_apply=False,
    export_texcoords=True, export_normals=True, export_tangents=True, export_materials="EXPORT",
    export_image_format="AUTO", export_jpeg_quality=92, export_skins=True, export_all_influences=False,
    export_def_bones=False, export_animations=True, export_animation_mode="ACTIONS", export_force_sampling=True,
    export_frame_step=1, export_anim_single_armature=True, export_reset_pose_bones=True,
    export_optimize_animation_size=True, export_morph=False, export_extras=False, export_cameras=False,
    export_lights=False, export_bake_animation=False, export_anim_slide_to_zero=True,
)
skipped = [k for k in want if k not in props]
bpy.ops.export_scene.gltf(**{k: v for k, v in want.items() if k in props})
log("exported", rc.GAME_GLB, f"{rc.GAME_GLB.stat().st_size / 1e6:.1f} MB", "unknown options:", skipped)

INFO_ALL = dict(fps=FPS, clips=INFO, leg_ratio=round(K, 4), handguard_ahead_m=round(READY_FWD, 3),
                sockets={n: [round(x, 4) for x in m.translation] for n, m in SOCK_REST.items()})
(rc.WORK / "clips.json").write_text(json.dumps(INFO_ALL, indent=1))
lod1.hide_render = True
lod1.hide_set(True)
bpy.ops.file.pack_all()
bpy.ops.wm.save_as_mainfile(filepath=str(rc.HERE / "rain.blend"), compress=True)
log("saved rain.blend")
if ARGS.no_render:
    sys.exit(0)

# --------------------------------------------------------------------------------------------- renders
sys.path.insert(0, str(rc.REPO / "tools"))
os.environ["VALETF_RENDER_CPU"] = "1"
import blender_common as bc  # noqa: E402

rc.RENDERS.mkdir(parents=True, exist_ok=True)
MAKO = "game/assets/models/weapons/mako/mako_base.glb"
mako = next(p for p in (rc.REPO / MAKO, rc.main_checkout() / MAKO)
            if p.exists() and not p.read_bytes()[:7] == b"version")  # an unfetched LFS pointer is text
bpy.ops.import_scene.gltf(filepath=str(mako))
gun_parts = [o for o in bpy.context.selected_objects if o.type == "MESH"]
for o in gun_parts:
    mw = o.matrix_world.copy()
    o.parent = None
    o.matrix_world = mw
bpy.ops.object.select_all(action="DESELECT")
for o in gun_parts:
    o.select_set(True)
bpy.context.view_layer.objects.active = gun_parts[0]
bpy.ops.object.join()
gun = bpy.context.view_layer.objects.active
gun.name = "_Gun"
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
gun.hide_render = True
for o in [o for o in bpy.data.objects if o.type == "EMPTY" and o.name not in rc.SOCKETS and not o.children]:
    bpy.data.objects.remove(o)

SHEET = [
    ("Idle", 0.0), ("Walk_F", 0.25), ("Walk_B", 0.25), ("Jog_F", 0.25), ("Jog_B", 0.6), ("Sprint_F", 0.3),
    ("Crouch_Idle", 0.0), ("Crouch_F", 0.3), ("Jump_Start", 0.9), ("Fall", 0.5), ("Land", 0.15), ("Slide", 0.0),
    ("Reload", 0.18), ("Reload", 0.45), ("Death", 1.0), ("Hit", 0.4),
]
COLS = 4
copies = []
txt_mat = bc.material("_Label", (0.9, 0.9, 0.9), emission=(1, 1, 1), emission_strength=2.0)
for i, (clip, t) in enumerate(SHEET):
    keys = CLIP_DATA[clip]
    basis = keys[min(len(keys) - 1, int(round(t * (len(keys) - 1))))]
    r, c = divmod(i, COLS)
    at = Vector((c * 1.25, r * 0.6, -r * 2.45))
    r2 = rig.copy()
    r2.animation_data_clear()
    scene.collection.objects.link(r2)
    r2.location = at
    m2 = lod0.copy()
    scene.collection.objects.link(m2)
    m2.parent = r2
    m2.modifiers["Armature"].object = r2
    m2.hide_render = False
    for n, m in basis.items():
        pb = r2.pose.bones[n]
        pb.rotation_mode = "QUATERNION"
        pb.rotation_quaternion = m.to_quaternion()
        pb.location = m.translation
    bpy.context.view_layer.update()
    if clip != "Death":
        g = gun.copy()
        scene.collection.objects.link(g)
        g.hide_render = False
        g.matrix_world = r2.matrix_world @ r2.pose.bones["hand_r"].matrix @ K_R
        copies.append(g)
    cu = bpy.data.curves.new(f"_t{i}", "FONT")
    cu.body = f"{clip} {int(t * 100)}%"
    cu.size = 0.13
    cu.align_x = "CENTER"
    tx = bpy.data.objects.new(f"_t{i}", cu)
    scene.collection.objects.link(tx)
    tx.data.materials.append(txt_mat)
    tx.location = at + Vector((0, -0.45, -0.05))
    tx.rotation_euler = (math.radians(70), 0, math.radians(20))
    copies += [r2, m2, tx]
lod0.hide_render = True

bc.setup_studio(scene, bg=(0.20, 0.21, 0.24), strength=1.0)
for o in [o for o in bpy.data.objects if o.name.startswith("L_")]:
    o.hide_render = True
sun = bpy.data.objects.new("_Sun", bpy.data.lights.new("_Sun", "SUN"))
sun.data.energy = 3.5
sun.rotation_euler = (math.radians(50), 0, math.radians(-30))
scene.collection.objects.link(sun)
fill = bpy.data.objects.new("_Fill", bpy.data.lights.new("_Fill", "SUN"))
fill.data.energy = 1.2
fill.rotation_euler = (math.radians(60), 0, math.radians(150))
scene.collection.objects.link(fill)
bc.setup_cycles_gpu(scene, samples=24)
scene.render.resolution_x, scene.render.resolution_y = 2000, 2300
cam_d = bpy.data.cameras.new("_SheetCam")
cam_d.type = "ORTHO"
cam = bpy.data.objects.new("_SheetCam", cam_d)
scene.collection.objects.link(cam)
rows = math.ceil(len(SHEET) / COLS)
center = Vector(((COLS - 1) * 1.25 / 2, (rows - 1) * 0.3, -(rows - 1) * 2.45 / 2 + 0.85))
d = Vector((0.45, -1.0, 0.18)).normalized()
cam.location = center + d * 30
cam.rotation_euler = (center - cam.location).to_track_quat("-Z", "Y").to_euler()
cam_d.ortho_scale = rows * 2.45 * 1.04
cam_d.clip_end = 100
scene.camera = cam
sheet = rc.RENDERS / "rain_poses_sheet.png"
scene.render.filepath = str(sheet)
bpy.ops.render.render(write_still=True)
log("contact sheet", sheet)

# Turnaround of the idle pose with the gun, and the LOD comparison.
for o in copies:
    o.hide_render = True
bpy.data.objects.remove(cam)
pose_rig(CLIP_DATA["Idle"][0])
lod0.hide_render = False
g = gun.copy()
scene.collection.objects.link(g)
g.hide_render = False
g.matrix_world = rig.pose.bones["hand_r"].matrix @ K_R
for o in [o for o in bpy.data.objects if o.name.startswith("L_")]:
    o.hide_render = False
sun.hide_render = fill.hide_render = True
paths = bc.render_views(str(rc.RENDERS), "rain", objs=[lod0], views=("front", "right", "back", "three_quarter"),
                        res=(900, 1200), engine="CYCLES", samples=32, lens=70)
lod1.hide_set(False)
lod1.hide_render = False
lod1.location.x = 0.0
r1 = rig.copy()
r1.animation_data_clear()
scene.collection.objects.link(r1)
r1.location.x = 1.2
lod1.parent = r1
lod1.modifiers["Armature"].object = r1
for n, m in CLIP_DATA["Idle"][0].items():
    r1.pose.bones[n].rotation_quaternion = m.to_quaternion()
    r1.pose.bones[n].location = m.translation
bpy.context.view_layer.update()
paths += bc.render_views(str(rc.RENDERS), "rain_lod0_lod1", objs=[lod0, lod1], views=("three_quarter",),
                         res=(1400, 1000), engine="CYCLES", samples=24, lens=70)
bc.contact_sheet(paths[:4], str(rc.RENDERS / "rain_turnaround.png"), cols=4)


def to_jpeg(png):
    """Review renders are kept as JPEG (plain git, not LFS); the PNG goes."""
    import numpy as np

    png = Path(png)
    src = bpy.data.images.load(str(png), check_existing=False)
    w, h = src.size
    px = np.empty(w * h * 4, dtype=np.float32)
    src.pixels.foreach_get(px)
    img = bpy.data.images.new("_jpeg", w, h, alpha=False)  # a loaded PNG would save as PNG whatever its name
    img.pixels.foreach_set(px)
    img.file_format = "JPEG"
    img.filepath_raw = str(png.with_suffix(".jpg"))
    img.save(filepath=str(png.with_suffix(".jpg")), quality=90)
    for i in (src, img):
        bpy.data.images.remove(i)
    png.unlink()


for p in [sheet, rc.RENDERS / "rain_turnaround.png", *paths]:
    to_jpeg(p)
log("renders done")
