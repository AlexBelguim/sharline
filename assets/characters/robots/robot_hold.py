"""The game's third-person gun hold, ported to Blender for review renders of the robot frames (render_hold.py).

It follows `game/crates/val_etf/src/render/rain.rs` `pose_rain` and `rain_ik.rs`:
- the gun points along the look; a gun with a stock has its butt (the rear face of what hangs on `*_SOCKET_Stock`) at
  the right shoulder joint plus `hold.pocket` plus the frame's `gun_offset` (frames.ron), both in the gun's axes
  (+X right, +Y up, +Z back); a gun without one sits at the right hand's socket;
- when the left hand cannot reach the support socket (the deepest `*_SOCKET_LeftHand`) with `hold.reach` of its arm,
  the gun slides back along its bore, `hold.max_slide_m` at most;
- two-bone IK puts the right hand's socket on the grip and the left hand's on the support (each through its grip
  kind's `offset` and `turn`), the elbows bending toward the poles the game uses; the fingers take the grip kinds'
  poses. (The game also rolls the forearm about its length; the review leaves the roll out.)
Lowered poses (sprint, reload) keep the gun in the right hand as the clip has it, moved by the frame's offset with
the right hand following, like the game.

Axes: Blender, metres, the robot faces -Y, its right is -X. A gun's own frame: muzzle -Y, up +Z.
"""
import math
import re
import sys
from pathlib import Path

import bpy
from mathutils import Matrix, Quaternion, Vector
from mathutils.bvhtree import BVHTree

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
GAME = REPO / "game" / "assets"
sys.path.insert(0, str(REPO / "assets" / "characters" / "rain"))
import ron_lite  # noqa: E402

ANIM = ron_lite.load(GAME / "data" / "player_anim.ron")
MODELS = ron_lite.load(GAME / "data" / "weapon_models.ron")
ATTS = {a["id"]: a for a in ron_lite.load(GAME / "data" / "attachments.ron")["attachments"]}
FRAMES = ron_lite.load(GAME / "data" / "frames.ron")["frames"]
PARTS = {p["id"]: p for p in MODELS["parts"]}
HOLD, HANDS = ANIM["hold"], ANIM["hands"]
K = Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1)))  # glTF axes in Blender's
K_INV = K.inverted()
FINGERS = ("index", "middle", "ring", "pinky")


def frame_b(m):
    """A frame in a glTF socket's axes, in Blender's."""
    return K @ m @ K_INV


def gun_axes(v):
    """A vector in the gun's game axes (+X right, +Y up, +Z back) in Blender's (right -X, up +Z, back +Y)."""
    return Vector((-v[0], v[2], v[1]))


def trs(t, q):
    return Matrix.Translation(Vector(t)) @ q.to_matrix().to_4x4()


def rot(m):
    return m.to_3x3().normalized().to_quaternion()


def plain(name):
    return re.sub(r"\.\d{3}$", "", name)


def grip_place(g):
    x, y, z = (math.radians(a) for a in g["turn"])
    q = Quaternion((1, 0, 0), x) @ Quaternion((0, 1, 0), y) @ Quaternion((0, 0, 1), z)
    return Matrix.Translation(Vector(g["offset"])) @ q.to_matrix().to_4x4()


def grip(kind, right):
    g = HANDS["grips"]
    return g.get(kind) or g[HANDS["default_right" if right else "default_support"]]


def kind_of(rules, default, name):
    return next((r["kind"] for r in rules if r["text"] in name), default)


def default_part(cat, weapon):
    return next((a["id"] for a in ATTS.values()
                 if a["cat"] == cat and weapon in a.get("default_for", []) and a["id"] in PARTS), None)


def gun_offset(model):
    """The frame wearing `model`'s `gun_offset` (frames.ron), zero when none."""
    for f in FRAMES:
        if f.get("model") == model and f.get("gun_offset"):
            return tuple(f["gun_offset"])
    return (0.0, 0.0, 0.0)


def one_handed(model):
    """Whether the frame wearing `model` keeps its left arm off the gun: a claw (frames.ron `one_handed`, or
    `melee_only`: SCRAP CLAW)."""
    return any(f.get("model") == model and (f.get("one_handed") or f.get("melee_only")) for f in FRAMES)


def melee_only(model):
    """Whether the frame wearing `model` carries no guns (frames.ron `melee_only`: SCRAP CLAW, DIRECTION_LOG 34)."""
    return any(f.get("model") == model and f.get("melee_only") for f in FRAMES)


def claw_place(key):
    """A claw key's place from the left shoulder (`player_anim.ron` claw, the player's axes), in Blender's."""
    c = ANIM["claw"]
    return gun_axes(c[{"rest": "hang", "windup": "windup", "from": "sweep_from", "to": "sweep_to",
                       "guard": "guard"}[key]])


# ------------------------------------------------------------------------------------------------ the rig


class Hold:
    def __init__(self, rig, prefix):
        self.rig = rig
        self.socket = {"r": bpy.data.objects[f"{prefix}_SOCKET_HandR"], "l": bpy.data.objects[f"{prefix}_SOCKET_HandL"]}
        self.gun = None
        # The fingers' hinges from the rest pose, as HandRig::new takes them (a pose bone's turn is from its rest).
        if rig.animation_data:
            rig.animation_data.action = None
        for pb in rig.pose.bones:
            pb.rotation_mode = "QUATERNION"
            pb.rotation_quaternion = (1, 0, 0, 0)
            pb.location = (0, 0, 0)
        self.update()
        self.hands = {s: self.hand_rig(s) for s in ("r", "l")}
        # A claw's jaws (SC2): each hinge socket's X axis in its bone's rest frame.
        self.jaws = []
        for s in ("JawA", "JawB"):
            sock = bpy.data.objects.get(f"{prefix}_SOCKET_{s}")
            if sock is None:
                continue
            b = rig.data.bones[sock.parent_bone]
            ax = sock.matrix_world.to_3x3().col[0].normalized()
            self.jaws.append((b.name, ((rig.matrix_world.to_3x3() @ b.matrix_local.to_3x3()).inverted() @ ax).normalized()))

    def update(self):
        bpy.context.view_layer.update()

    def world(self, name):
        return self.rig.matrix_world @ self.rig.pose.bones[name].matrix

    def set_world(self, name, m):
        self.rig.pose.bones[name].matrix = self.rig.matrix_world.inverted() @ m
        self.update()

    def arm_length(self, s):
        mu, ml, mh = (self.world(f"{b}_{s}").translation for b in ("upperarm", "lowerarm", "hand"))
        return (ml - mu).length + (mh - ml).length

    def pose_clip(self, clip, t, pitch_deg=0.0, lowered=False, lean_deg=0.0, no_gun=False):
        """A clip's pose, the look's pitch shared down the spine as the game does (`aim.pitch_*`), then (unless the
        gun is lowered, or there is none: `no_gun`, a melee-only frame) the gun lock: spine_01..03 turned
        (`aim.lock_spine`) so the gun the clip puts in the right hand points `aim.lock` of the way onto the look
        (`rain.rs` `gun_lock`). `lean_deg`: SCRAP CLAW's speed burst leans the spine forward (as looking that much further
        down would, the neck and head keeping the look)."""
        ad = self.rig.animation_data
        act = bpy.data.actions[clip]
        ad.action = act
        try:
            ad.action_slot = act.slots[0]
        except Exception:
            pass
        f0, f1 = act.frame_range
        bpy.context.scene.frame_set(int(round(f0 + (f1 - f0) * t)))
        self.update()
        if pitch_deg:
            aim = ANIM["aim"]
            shares = list(aim["pitch_spine"]) + [aim["pitch_neck"], aim["pitch_head"]]
            for name, share in zip(("spine_01", "spine_02", "spine_03", "neck_01", "head"), shares):
                m = self.world(name)
                q = Quaternion((1, 0, 0), math.radians(-pitch_deg * share))  # looking up tips the body back
                r = Matrix.Translation(m.translation) @ q.to_matrix().to_4x4() @ Matrix.Translation(-m.translation)
                self.set_world(name, r @ m)
        if lean_deg:
            aim = ANIM["aim"]
            for name, share in zip(("spine_01", "spine_02", "spine_03"), aim["pitch_spine"]):
                m = self.world(name)
                q = Quaternion((1, 0, 0), math.radians(lean_deg * share))  # looking down tips the body forward
                r = Matrix.Translation(m.translation) @ q.to_matrix().to_4x4() @ Matrix.Translation(-m.translation)
                self.set_world(name, r @ m)
        aim = ANIM["aim"]
        if not lowered and not no_gun and aim["lock"] > 0:
            ahead = (self.socket["r"].matrix_world.to_3x3().normalized() @ Vector((0, -1, 0))).normalized()
            p = math.radians(pitch_deg)
            look = Vector((0, -math.cos(p), math.sin(p)))
            fix = Quaternion().slerp(ahead.rotation_difference(look), aim["lock"])
            for name, share in zip(("spine_01", "spine_02", "spine_03"), aim["lock_spine"]):
                m = self.world(name)
                q = Quaternion().slerp(fix, share)
                r = Matrix.Translation(m.translation) @ q.to_matrix().to_4x4() @ Matrix.Translation(-m.translation)
                self.set_world(name, r @ m)
        # The clip's pose is now the bones' own: freeze it so the IK can change it.
        snapshot = {pb.name: pb.matrix.copy() for pb in self.rig.pose.bones}
        ad.action = None
        for pb in self.rig.pose.bones:
            pb.matrix = snapshot[pb.name]
            bpy.context.view_layer.update()

    # -------------------------------------------------------------------------------------------- IK
    def solve(self, shoulder, elbow, wrist, target, pole):
        """rain_ik::Limb::solve."""
        a, b = (elbow - shoulder).length, (wrist - elbow).length
        to = target - shoulder
        d = min(max(to.length, abs(a - b) + 1e-4), a + b - 1e-4)
        direction = to.normalized() if to.length > 1e-9 else Vector((0, -1, 0))
        cos = min(max((a * a + d * d - b * b) / max(2 * a * d, 1e-6), -1.0), 1.0)
        sin = math.sqrt(max(1 - cos * cos, 0.0))
        side = pole - shoulder
        perp = side - direction * side.dot(direction)
        perp = perp.normalized() if perp.length > 1e-9 else direction.orthogonal().normalized()
        return shoulder + direction * (a * cos) + perp * (a * sin), shoulder + direction * d

    def reach(self, s, target, pole_off):
        """rain_ik::reach (no roll): the hand's socket onto `target`, the elbow toward its pole. Returns the miss."""
        up, lo, ha = f"upperarm_{s}", f"lowerarm_{s}", f"hand_{s}"
        mu, ml, mh = self.world(up), self.world(lo), self.world(ha)
        s_rel = mh.inverted() @ self.socket[s].matrix_world
        want = target @ s_rel.inverted()
        pole = ml.translation + Vector(pole_off)
        elbow, wrist = self.solve(mu.translation, ml.translation, mh.translation, want.translation, pole)
        turn_u = (ml.translation - mu.translation).rotation_difference(elbow - mu.translation)
        new_u = turn_u @ rot(mu)
        turn_l = (turn_u @ (mh.translation - ml.translation)).rotation_difference(wrist - elbow)
        new_l = turn_l @ turn_u @ rot(ml)
        self.set_world(up, trs(mu.translation, new_u))
        self.set_world(lo, trs(elbow, new_l))
        self.set_world(ha, trs(wrist, rot(want)))
        return (self.socket[s].matrix_world.translation - target.translation).length

    # -------------------------------------------------------------------------------------------- fingers
    def hand_rig(self, side):
        """rain_ik::HandRig::new from the current pose of the hand."""
        def pos(n):
            return self.world(n).translation.copy()

        s = rot(self.socket[side].matrix_world)
        n = (s @ Vector((1, 0, 0) if side == "r" else (0, 0, 1))).normalized()
        along = (pos(f"middle_01_{side}") - pos(f"hand_{side}")).normalized()
        bones = []

        def push(name, d, spread, oppose, slot):
            r = rot(self.world(name)).inverted()
            hinge = d.cross(n)
            hinge = hinge.normalized() if hinge.length > 1e-9 else Vector((1, 0, 0))
            bones.append(dict(name=name, hinge=(r @ hinge).normalized(), normal=(r @ n).normalized(), spread=spread,
                              oppose=r @ oppose if oppose.length > 1e-9 else Vector(), slot=slot))

        mid_dir = pos(f"middle_02_{side}") - pos(f"middle_01_{side}")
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
            push(j[0], d1, math.atan2(a.cross(b).dot(n), a.dot(b)), Vector(), ("finger", k, 0))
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

    def pose_fingers(self, bones, p):
        def aa(axis, angle):
            return Quaternion(axis, angle) if axis.length > 1e-9 else Quaternion()

        for b in bones:
            slot = b["slot"]
            if slot[0] == "cup":
                turn = aa(b["hinge"], math.radians(p["cup"]) * slot[1])
            elif slot[0] == "finger":
                _, f, j = slot
                close = aa(b["normal"], b["spread"] * p["together"]) if j == 0 else Quaternion()
                turn = close @ aa(b["hinge"], math.radians(p[FINGERS[f]][j]))
            else:
                j, th = slot[1], p["thumb"]
                if j == 0:
                    turn = aa(b["oppose"], math.radians(th[0])) @ aa(b["hinge"], math.radians(th[1]))
                else:
                    turn = aa(b["hinge"], math.radians(th[2] if j == 1 else th[3]))
            self.rig.pose.bones[b["name"]].rotation_mode = "QUATERNION"
            self.rig.pose.bones[b["name"]].rotation_quaternion = turn.normalized()
        self.update()

    # -------------------------------------------------------------------------------------------- guns
    def assemble(self, gun, parts):
        """WeaponModels::spawn: the base under a root, each part under its socket; measured as rain_ik does."""
        self.clear()
        root = bpy.data.objects.new("_GunRoot", None)
        bpy.context.scene.collection.objects.link(root)
        made = [root]

        def load(rel):
            before = set(bpy.data.objects)
            # The .blend's own "glTF Material Output" group has only the sockets its export needed; the importer would reuse it
            # and miss the ones the guns' materials ask for.
            for g in bpy.data.node_groups:
                if g.name.startswith("glTF Material Output"):
                    g.name = "robot export output"
            bpy.ops.import_scene.gltf(filepath=str(GAME / rel))
            new = [o for o in bpy.data.objects if o not in before]
            made.extend(new)
            return new

        def roots(objs):
            s = set(objs)
            return [o for o in objs if o.parent not in s]

        base = load(gun["base"])
        for o in roots(base):
            o.parent = root
        by_name = {plain(o.name): o for o in base}
        stock = []
        for pid in parts:
            part = PARTS[pid]
            sock = by_name.get(f"{gun['prefix']}_SOCKET_{part['socket']}")
            if sock is None:
                continue
            objs = load(part["file"])
            for o in roots(objs):
                o.parent = sock
            for o in objs:
                by_name.setdefault(plain(o.name), o)
            if part["socket"] == "Stock":
                stock = [o for o in objs if o.type == "MESH"]
        self.update()

        def depth(o):
            d = 0
            while o.parent is not None:
                d, o = d + 1, o.parent
            return d

        lefts = [o for o in made if plain(o.name).endswith("_SOCKET_LeftHand")]
        left = max(lefts, key=depth) if lefts else None
        butt = front = None
        if stock:
            pts = [o.matrix_world @ Vector(c) for o in stock for c in o.bound_box]
            pads = [o.matrix_world @ Vector(c) for o in stock if "ButtPad" in o.name for c in o.bound_box]
            use = pads or pts
            xs, zs = [p.x for p in use], [p.z for p in use]
            butt = Vector(((min(xs) + max(xs)) / 2, max(p.y for p in use), (min(zs) + max(zs)) / 2))
            front = min(p.y for p in pts)
        self.gun = dict(root=root, objs=made, left=left, butt=butt, front=front, stock=stock,
                        right_kind=kind_of(HANDS["right"], HANDS["default_right"], gun["prefix"]),
                        support_kind=kind_of(HANDS["support"], HANDS["default_support"],
                                             plain(left.name) if left else ""))
        return self.gun

    def clear(self):
        if self.gun:
            for o in self.gun["objs"]:
                if o.name in bpy.data.objects:
                    bpy.data.objects.remove(o, do_unlink=True)
        self.gun = None

    def pose_jaws(self, deg):
        """The claw's jaws open `deg` each about their hinges (the game's ClawRig)."""
        for bone, axis in self.jaws:
            pb = self.rig.pose.bones[bone]
            pb.rotation_mode = "QUATERNION"
            pb.rotation_quaternion = Quaternion(axis, math.radians(deg))
        self.update()

    def claw(self, key="rest", deg=None, toward=None, u=1.0):
        """The claw arm (a one-handed frame's left arm) at a key's place (or `u` of the way from `toward`'s), lined
        up with the arm as the game does (`render::claw::reach_turn`), the elbow toward its pole; the jaws at `deg`
        (the rest angle by default)."""
        c = ANIM["claw"]
        sl = self.world("upperarm_l").translation
        at = sl + (claw_place(toward).lerp(claw_place(key), u) if toward else claw_place(key))
        sock = self.socket["l"].matrix_world
        if key == "guard":
            # The guard: the claw (along the hand bone) pointing along `guard_dir`, the elbow toward `guard_pole`.
            hand_axis = (self.world("hand_l").to_3x3() @ Vector((0, 1, 0))).normalized()
            turn = hand_axis.rotation_difference(gun_axes(c["guard_dir"]).normalized()) @ rot(sock)
            self.reach("l", trs(at, turn), tuple(gun_axes(c["guard_pole"])))
            self.pose_jaws(c["guard_deg"] if deg is None else deg)
            return
        was, want = (sock.translation - sl).normalized(), (at - sl).normalized()
        turn = was.rotation_difference(want) @ rot(sock)
        self.reach("l", trs(at, turn), tuple(gun_axes(c["pole"])))
        self.pose_jaws(c["rest_deg"] if deg is None else deg)

    def free_arm(self):
        """A melee-only frame's free right arm (`render::claw::free_arm`): hanging at `claw.free_r` from the right
        shoulder and swinging opposite the right foot (`free_swing` of the feet's fore-and-aft spread, rising
        `free_lift` per metre forward), the hand along the arm, the elbow toward `free_pole`, the fingers relaxed."""
        c = ANIM["claw"]
        # The game's z (back) is Blender's +Y: the right foot's z less the left's.
        stride = self.world("foot_r").translation.y - self.world("foot_l").translation.y
        swing = -c["free_swing"] * stride
        place = Vector(c["free_r"]) + Vector((0.0, c["free_lift"] * max(-swing, 0.0), swing))
        sr = self.world("upperarm_r").translation
        at = sr + gun_axes(place)
        sock = self.socket["r"].matrix_world
        hand_axis = (self.world("hand_r").to_3x3() @ Vector((0, 1, 0))).normalized()
        turn = hand_axis.rotation_difference((at - sr).normalized()) @ rot(sock)
        self.reach("r", trs(at, turn), tuple(gun_axes(c["free_pole"])))
        pose = HANDS["poses"].get(HANDS["reload_pose"])
        if pose:
            self.pose_fingers(self.hands["r"], pose)

    def hold(self, offset, pitch_deg=0.0, lowered=False, reload=None, one_handed=False):
        """Seats the gun like the game and puts both hands on it. Lowered (sprint, `reload`: reload by default) the gun
        is in the right hand as the clip has it, moved by the offset with the right hand following (a robot's stock
        stays out of its chest); the left hand plays the reload, else holds the support. Returns the numbers the
        review prints."""
        reload = lowered if reload is None else reload
        g = self.gun
        root = g["root"]
        look = Quaternion((1, 0, 0), math.radians(-pitch_deg))  # the muzzle (-Y) tipped up by the pitch
        R = look.to_matrix()
        hand = self.socket["r"].matrix_world
        sl = self.world("upperarm_l").translation
        sr = self.world("upperarm_r").translation
        slide = 0.0
        grip_r, grip_l = grip(g["right_kind"], True), grip(g["support_kind"], False)
        moved = lowered and g["butt"] is not None and any(offset)
        if lowered:
            m = hand.copy()  # in the right hand as the clip has it
            if moved:
                m.translation = hand.translation + hand.to_3x3().normalized() @ gun_axes(offset)
            root.matrix_world = m
            self.update()
        else:
            if g["butt"] is not None:
                at = sr + R @ (gun_axes(HOLD["pocket"]) + gun_axes(offset))
                origin = at - R @ g["butt"]
            else:
                origin = hand.translation.copy()  # a pistol: in the right hand as the clip has it
            root.matrix_world = trs(origin, look)
            self.update()
            if g["left"] is not None and g["butt"] is not None and not one_handed:
                left_t = (g["left"].matrix_world @ frame_b(grip_place(grip_l))).translation
                over = (left_t - sl).length - self.arm_length("l") * HOLD["reach"]
                if over > 0:
                    slide = min(over, HOLD["max_slide_m"])
                    root.matrix_world = trs(origin + R @ Vector((0, slide, 0)), look)
                    self.update()
        miss_r = miss_l = 0.0
        sides = []
        if not lowered or moved:
            target_r = root.matrix_world @ frame_b(grip_place(grip_r))
            miss_r = self.reach("r", target_r, (0.1 * -1, 0.0, -0.3))
            sides.append(("r", grip_r))
        if one_handed:
            self.claw()
        elif not reload and g["left"] is not None:
            target_l = g["left"].matrix_world @ frame_b(grip_place(grip_l))
            miss_l = self.reach("l", target_l, (0.1, 0.0, -0.3))
            sides.append(("l", grip_l))
        for side, kind in sides:
            pose = HANDS["poses"].get(kind["pose"])
            if pose:
                self.pose_fingers(self.hands[side], pose)
        return dict(slide=round(slide, 3), miss_r=round(miss_r, 3), miss_l=round(miss_l, 3))


# ------------------------------------------------------------------------------------------------ the torso


def torso_shells(lod0):
    """The posed shells on the chest, the waist above the belt and the clavicles (pads, caps): one dict each, with
    its BVH (`bvh`) and its axis-aligned bounds (`lo`, `hi`)."""
    dg = bpy.context.evaluated_depsgraph_get()
    ev = lod0.evaluated_get(dg)
    me = ev.to_mesh()
    keep = {lod0.vertex_groups[n].index for n in ("spine_03", "spine_02", "clavicle_r", "clavicle_l")
            if n in lod0.vertex_groups}
    src = lod0.data
    vb = [v.groups[0].group if v.groups else -1 for v in src.vertices]
    verts = [v.co.copy() for v in me.vertices]
    polys = [list(p.vertices) for p in me.polygons if vb[p.vertices[0]] in keep]
    ev.to_mesh_clear()
    parent = list(range(len(verts)))

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a

    for p in polys:
        for v in p[1:]:
            ra, rb = find(p[0]), find(v)
            if ra != rb:
                parent[ra] = rb
    groups = {}
    for p in polys:
        groups.setdefault(find(p[0]), []).append(p)
    out = []
    for ps in groups.values():
        pts = [verts[i] for p in ps for i in p]
        lo = Vector((min(v.x for v in pts), min(v.y for v in pts), min(v.z for v in pts)))
        hi = Vector((max(v.x for v in pts), max(v.y for v in pts), max(v.z for v in pts)))
        out.append(dict(bvh=BVHTree.FromPolygons(verts, ps), lo=lo, hi=hi))
    return out


def inside(shells, p):
    """A point inside any closed shell (odd crossings along a ray; one shell at a time, so overlaps cannot fool it)."""
    d = Vector((0.31, 0.79, 0.53)).normalized()
    for s in shells:
        b = s["bvh"]
        n, at = 0, p.copy()
        while True:
            loc, *_ = b.ray_cast(at, d, 5.0)
            if loc is None:
                break
            n += 1
            at = loc + d * 1e-5
        if n % 2 == 1:
            return True
    return False


def stock_in_torso(hold, shells):
    """Points along the stock's axis (and 2 cm round it) that are inside a torso shell."""
    g = hold.gun
    if g["butt"] is None:
        return 0
    m = g["root"].matrix_world
    n = 0
    for k in range(9):
        y = g["butt"].y + (g["front"] - g["butt"].y) * k / 8
        for dx, dz in ((0, 0), (0.02, 0), (-0.02, 0), (0, 0.02), (0, -0.02)):
            if inside(shells, m @ Vector((g["butt"].x + dx, y, g["butt"].z + dz))):
                n += 1
    return n


def stock_box(hold):
    """The stock's world bounds (its meshes' corners), or None for a gun without one."""
    g = hold.gun
    if not g["stock"]:
        return None
    pts = [o.matrix_world @ Vector(c) for o in g["stock"] for c in o.bound_box]
    return (Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts))),
            Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts))))


def box_hits(hold, shells):
    """How many torso shells' bounds the stock's bounds overlap (the coarse check the game's test makes)."""
    box = stock_box(hold)
    if box is None:
        return 0
    lo, hi = box
    return sum(all(lo[k] < s["hi"][k] and s["lo"][k] < hi[k] for k in range(3)) for s in shells)
