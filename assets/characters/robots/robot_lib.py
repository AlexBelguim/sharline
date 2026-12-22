"""Shared kit for the robot player frames (DIRECTION_LOG 24, art/briefs/player_robots/README.md).

A frame is rigid hard-surface parts on Rain's game skeleton: every part is a closed shell bound 100 % to one bone of
`assets/characters/rain/rain.blend`, with the same 78 bone names and the same rest pose (1.70 m, T-pose). Rain's
clips, the hand IK, the finger poses and the springs then drive the robot as they drive her, with no skin weights.
The frame scripts (`frame_r6.py`, `frame_c3.py`) only place shells; this module does the rest:

- the geometry kit: frames (an origin and three axes), lofts of chamfered sections, prisms, cylinders, tubes,
  spheres, convex-edge bevels (their faces are remembered: they become the painted edge highlights);
- left-side parts mirror to the right (`_l` bones to `_r`), so a frame is symmetric unless a part says otherwise;
- one mesh per LOD (LOD1: the small details dropped, then collapsed), one UV atlas, weighted normals;
- the painted finish, baked in Cycles (CPU) from the zone colours: AO in the creases, light edges on the bevels,
  chipped paint, a little dirt toward the feet, a brushy multiply (`art/textures/worn_paint.png`), diagonal hazard
  stripes on `pattern` zones; base colour, ORM (AO, roughness, metallic) and emissive maps;
- sockets (`<P>_SOCKET_Halo` 0.22 m over the head top, the hand sockets exactly where Rain's are, so every gun's grip
  fits, `<P>_SOCKET_HeadTop`, `<P>_SOCKET_Back`), the game GLB with Rain's clips, the first-person arms GLB with
  their own atlas, and the review renders.

Axes (art/STYLE_GUIDE.md): metres, Blender Z up, the robot faces -Y, its RIGHT is -X.
"""
import json
import math
import os
import sys
import time
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
RAIN_BLEND = REPO / "assets" / "characters" / "rain" / "rain.blend"
GAME_CHARS = REPO / "game" / "assets" / "characters"
RENDERS = REPO / "art" / "briefs" / "player_robots" / "models"
WORN_PAINT = REPO / "art" / "textures" / "worn_paint.png"
T0 = time.time()

X, Y, Z = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))
FRONT = -Y
HALO_CLEARANCE = 0.22  # STYLE_GUIDE / HALO_SHIELD_SPEC: the halo socket sits 0.22 m above the top of the head


def log(*a):
    print(f"[robot {time.time() - T0:7.1f}s]", *a, flush=True)


# ================================================================================================ geometry kit
class Frame:
    """An origin and three unit axes. Points are (c0, c1, c2) along them; lofts run along axis 0 with their
    sections drawn in (axis 1, axis 2)."""

    def __init__(self, o, a0, a1, a2):
        self.o = Vector(o)
        self.a = [Vector(a0).normalized(), Vector(a1).normalized(), Vector(a2).normalized()]

    def p(self, c0=0.0, c1=0.0, c2=0.0):
        return self.o + self.a[0] * c0 + self.a[1] * c1 + self.a[2] * c2

    def at(self, c0=0.0, c1=0.0, c2=0.0):
        return Frame(self.p(c0, c1, c2), *self.a)

    def turn(self, *order):
        """The same origin with the axes reordered, e.g. turn(1, 0, 2) lofts along the old axis 1."""
        return Frame(self.o, *[self.a[i] for i in order])

    def tilt(self, axis, deg):
        """The frame turned `deg` about one of its own axes."""
        r = Matrix.Rotation(math.radians(deg), 3, self.a[axis])
        return Frame(self.o, *[r @ v for v in self.a])


def WX(o=(0, 0, 0)):
    """Extrude across X; sections are side profiles in (front = -Y, up)."""
    return Frame(o, X, FRONT, Z)


def WY(o=(0, 0, 0)):
    """Extrude toward the front (-Y); sections are front views in (x, up)."""
    return Frame(o, FRONT, X, Z)


def WZ(o=(0, 0, 0)):
    """Extrude upward; sections are plan views in (x, front = -Y)."""
    return Frame(o, Z, X, FRONT)


def crect(h1, h2, c=0.0, o1=0.0, o2=0.0):
    """A rectangle (half sizes h1, h2) centred on (o1, o2), counter-clockwise, each corner cut by `c` (a number,
    or four for the corners (+,+), (-,+), (-,-), (+,-)); a zero chamfer keeps the corner square. Lofted sections
    need the same corner pattern."""
    cs = c if isinstance(c, (tuple, list)) else (c, c, c, c)
    corners = [((h1, h2), (0, -1), (-1, 0)), ((-h1, h2), (1, 0), (0, -1)), ((-h1, -h2), (0, 1), (1, 0)),
               ((h1, -h2), (-1, 0), (0, 1))]
    pts = []
    for (x, y), d_in, d_out, k in [(cr[0], cr[1], cr[2], kk) for cr, kk in zip(corners, cs)]:
        if k > 0:
            pts.append((x + d_in[0] * k, y + d_in[1] * k))
            pts.append((x + d_out[0] * k, y + d_out[1] * k))
        else:
            pts.append((x, y))
    return [(x + o1, y + o2) for x, y in pts]


def circle(r, n=16, o1=0.0, o2=0.0, r2=None, phase=0.0):
    r2 = r if r2 is None else r2
    return [(o1 + r * math.cos(phase + 2 * math.pi * i / n), o2 + r2 * math.sin(phase + 2 * math.pi * i / n))
            for i in range(n)]


def poly_scale(pts, s1, s2=None, o1=0.0, o2=0.0):
    s2 = s1 if s2 is None else s2
    return [(x * s1 + o1, y * s2 + o2) for x, y in pts]


class Shape:
    """One closed shell in a temporary bmesh, in world (rest) coordinates."""

    def __init__(self, bm):
        self.bm = bm

    def bevel(self, w, segs=2, angle=30.0, convex=True):
        """Bevels the sharp convex edges (`w` metres, `segs` segments). The bevels' crest vertices (those with only
        bevel faces round them) are flagged: the painted edge highlight is a soft line along them."""
        bm = self.bm
        if w < 0.0035:
            segs = 1  # a small bevel reads as well with one segment
        fl = bm.faces.layers.int.get("bev") or bm.faces.layers.int.new("bev")
        vl = bm.verts.layers.int.get("crest") or bm.verts.layers.int.new("crest")
        edges = [e for e in bm.edges if e.is_manifold and e.calc_face_angle(0.0) > math.radians(angle)
                 and (e.is_convex or not convex)]
        if w > 0 and edges:
            r = bmesh.ops.bevel(bm, geom=edges, offset=w, offset_type="OFFSET", profile_type="SUPERELLIPSE",
                                segments=segs, profile=0.5, affect="EDGES", clamp_overlap=True)
            for f in r["faces"]:
                f[fl] = 1
            for v in r["verts"]:
                if v.link_faces and all(f[fl] for f in v.link_faces):
                    v[vl] = 1
        return self

    def panels(self, min_area=0.0016, w=0.006, d=0.0022, raised=False, normal=None, min_dot=0.6):
        """Panel seams on the big faces (call before `bevel`): each face over `min_area` gets a V-groove `w` in from
        its edges, or, `raised`, becomes a sub-panel standing `d` proud with a chamfered rim. `normal` limits it to
        faces turned that way."""
        bm = self.bm
        nv = Vector(normal).normalized() if normal is not None else None
        faces = [f for f in bm.faces if len(f.verts) >= 4 and f.calc_area() >= min_area
                 and min(e.calc_length() for e in f.edges) > 4.5 * w
                 and (nv is None or f.normal.dot(nv) >= min_dot)]
        if not faces:
            return self
        if raised:
            bmesh.ops.inset_individual(bm, faces=faces, thickness=w, depth=d, use_even_offset=True)
        else:
            bmesh.ops.inset_individual(bm, faces=faces, thickness=w, depth=-d, use_even_offset=True)
            bmesh.ops.inset_individual(bm, faces=faces, thickness=w * 0.7, depth=d, use_even_offset=True)
        return self

    def mirrored(self):
        """A copy mirrored across X (left to right)."""
        bm = self.bm.copy()
        for v in bm.verts:
            v.co.x = -v.co.x
        bmesh.ops.reverse_faces(bm, faces=bm.faces[:])
        return Shape(bm)

    def moved(self, d):
        bm = self.bm.copy()
        for v in bm.verts:
            v.co += Vector(d)
        return Shape(bm)

    def transformed(self, m):
        bm = self.bm.copy()
        bm.transform(m)
        if m.to_3x3().determinant() < 0:
            bmesh.ops.reverse_faces(bm, faces=bm.faces[:])
        return Shape(bm)

    def data(self):
        bm = self.bm
        bm.verts.index_update()
        lay = bm.verts.layers.int.get("crest")
        verts = [tuple(v.co) for v in bm.verts]
        faces = [[v.index for v in f.verts] for f in bm.faces]
        crest = [v[lay] if lay else 0 for v in bm.verts]
        return verts, faces, crest


def _closed(bm):
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return Shape(bm)


def loft(F, secs, caps=(True, True), bevel=0.0, segs=2, angle=30.0, panel=None):
    """A shell through sections [(c0, [(c1, c2), ...]), ...] (same point count, drawn counter-clockwise).
    `panel`: True or the arguments of `Shape.panels` (seams on the big faces, before the bevel)."""
    bm = bmesh.new()
    rings = [[bm.verts.new(F.p(c0, u, v)) for (u, v) in poly] for c0, poly in secs]
    n = len(rings[0])
    assert all(len(r) == n for r in rings), "lofted sections need the same point count"
    for r0, r1 in zip(rings, rings[1:]):
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((r0[i], r0[j], r1[j], r1[i]))
    if caps[0]:
        bm.faces.new(list(reversed(rings[0])))
    if caps[1]:
        bm.faces.new(rings[-1])
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=1e-6)
    s = _closed(bm)
    if panel:
        s.panels(**(panel if isinstance(panel, dict) else {}))
    return s.bevel(bevel, segs, angle) if bevel > 0 else s


def prism(F, poly, c0a, c0b, bevel=0.0, segs=2, angle=30.0, panel=None):
    """`poly` (in axes 1, 2) extruded along axis 0 from c0a to c0b."""
    return loft(F, [(c0a, poly), (c0b, poly)], bevel=bevel, segs=segs, angle=angle, panel=panel)


def box(F, c, h, ch=0.0, bevel=0.0, segs=2, panel=None):
    """A box centred at `c` (frame coordinates) with half sizes `h`, its axis-0 edges cut by `ch`."""
    G = F.at(*c)
    return prism(G, crect(h[1], h[2], ch), -h[0], h[0], bevel=bevel, segs=segs, panel=panel)


def cyl(F, c0a, c0b, r, n=16, rb=None, o1=0.0, o2=0.0, bevel=0.0, segs=2):
    """A cylinder (a frustum with `rb`) along axis 0 from c0a to c0b, centred on (o1, o2)."""
    rb = r if rb is None else rb
    return loft(F, [(c0a, circle(r, n, o1, o2)), (c0b, circle(rb, n, o1, o2))], bevel=bevel, segs=segs,
                angle=40.0)


def tube(F, c0a, c0b, r_out, r_in, n=20, o1=0.0, o2=0.0):
    """A ring: the space between two cylinders along axis 0."""
    bm = bmesh.new()
    rings = []
    for c0 in (c0a, c0b):
        rings.append([bm.verts.new(F.p(c0, u, v)) for (u, v) in circle(r_out, n, o1, o2)])
        rings.append([bm.verts.new(F.p(c0, u, v)) for (u, v) in circle(r_in, n, o1, o2)])
    oa, ia, ob, ib = rings
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((oa[i], oa[j], ob[j], ob[i]))
        bm.faces.new((ib[i], ib[j], ia[j], ia[i]))
        bm.faces.new((ia[i], ia[j], oa[j], oa[i]))
        bm.faces.new((ob[i], ob[j], ib[j], ib[i]))
    return _closed(bm)


def sphere(c, r, n=16, rings=10, scale=(1, 1, 1)):
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=n, v_segments=rings, radius=r)
    for v in bm.verts:
        v.co = Vector((v.co.x * scale[0], v.co.y * scale[1], v.co.z * scale[2])) + Vector(c)
    return _closed(bm)


def bolt(c, normal, r=0.0075, h=0.006, n=6):
    """A hex bolt head standing on a surface at `c`, facing `normal`."""
    a = Vector(normal).normalized()
    ref = Z if abs(a.dot(Z)) < 0.9 else X
    b = (ref - a * ref.dot(a)).normalized()
    F = Frame(Vector(c) - a * 0.002, a, b, a.cross(b))
    return cyl(F, 0.0, h + 0.002, r, n, bevel=r * 0.25, segs=1)


def rod(p0, p1, r, n=8, bevel=0.0):
    """A cylinder between two world points."""
    p0, p1 = Vector(p0), Vector(p1)
    a = (p1 - p0).normalized()
    ref = Z if abs(a.dot(Z)) < 0.9 else X
    b = (ref - a * ref.dot(a)).normalized()
    F = Frame(p0, a, b, a.cross(b))
    return cyl(F, 0.0, (p1 - p0).length, r, n, bevel=bevel)


# ================================================================================================ the rig
def open_rain(prefix):
    """Rain's skeleton, clips and sockets with her meshes, material and maps taken out; the rig and sockets renamed
    for the frame (`<P>_Rig`, `<P>_SOCKET_*`), its pose at rest."""
    bpy.ops.wm.open_mainfile(filepath=str(RAIN_BLEND), load_ui=False)
    rig = bpy.data.objects["RAIN_Rig"]
    for name in ("RAIN_LOD0", "RAIN_LOD1"):
        ob = bpy.data.objects.get(name)
        if ob:
            me = ob.data
            bpy.data.objects.remove(ob, do_unlink=True)
            bpy.data.meshes.remove(me)
    for m in list(bpy.data.materials):
        bpy.data.materials.remove(m)
    for im in list(bpy.data.images):
        bpy.data.images.remove(im)
    rig.name = f"{prefix}_Rig"
    rig.data.name = f"{prefix}_Rig"
    for s in ("Halo", "HandR", "HandL"):
        bpy.data.objects[f"RAIN_SOCKET_{s}"].name = f"{prefix}_SOCKET_{s}"
    rig.animation_data.action = None
    for pb in rig.pose.bones:
        pb.rotation_mode = "QUATERNION"
        pb.rotation_quaternion = (1, 0, 0, 0)
        pb.location = (0, 0, 0)
        pb.scale = (1, 1, 1)
    scene = bpy.context.scene
    scene.render.fps = 30
    bpy.context.view_layer.update()
    return rig


def edit_skeleton(rig, edits):
    """Lengthens bones on both sides, e.g. {"clavicle": 0.075}: each named bone grows that many metres along itself
    and everything below it moves with its tail (a twist bone half-way down it moves half as far at its head).
    Rain's clips are rotations (and the pelvis's travel), so they play the same on the longer bones; the sockets on
    the hands move with them. "shoulder_lift" raises the whole arm by that much without turning the clavicle."""
    if not edits:
        return
    activate([rig])
    bpy.ops.object.mode_set(mode="EDIT")
    eb = rig.data.edit_bones
    for b in eb:
        b.use_connect = False
    for s in ("l", "r"):
        for c in eb[f"clavicle_{s}"].children_recursive:
            c.head.z += edits.get("shoulder_lift", 0.0)
            c.tail.z += edits.get("shoulder_lift", 0.0)
        for name, ext in edits.items():
            if name == "shoulder_lift":
                continue
            b = eb[f"{name}_{s}"]
            d = (b.tail - b.head).normalized() * ext
            for c in b.children_recursive:
                if c.parent == b and "twist" in c.name:
                    c.head += d * 0.5
                    c.tail += d
                else:
                    c.head += d
                    c.tail += d
            b.tail += d
    bpy.ops.object.mode_set(mode="OBJECT")
    bpy.context.view_layer.update()


LEG = ("thigh", "calf", "foot")


def record_legs(rig):
    """Both legs' poses (rig space) in every frame of every clip, to be given back by `replant_legs` after the leg
    bones' lengths have changed."""
    out = {}
    for act in bpy.data.actions:
        f0, f1 = (int(round(x)) for x in act.frame_range)
        rows = []
        for f in range(f0, f1 + 1):
            pose_clip(rig, act.name, (f - f0) / max(1, f1 - f0))
            rows.append({f"{b}_{s}": rig.pose.bones[f"{b}_{s}"].matrix.copy() for b in LEG for s in "lr"}
                        | {f"up_{s}": rig.pose.bones[f"thigh_{s}"].parent.matrix.copy() for s in "lr"})
        out[act.name] = (f0, rows)
    rig.animation_data.action = None
    rest_pose(rig)
    return out


def replant_legs(rig, legs):
    """Rewrites the leg curves of every clip for the edited thighs and calves: the ankles and feet stay where the
    clip put them, the knee keeps its side. Returns the worst ankle miss in metres."""
    rest = {b.name: b.matrix_local.copy() for b in rig.data.bones}
    miss = 0.0
    for name, (f0, rows) in legs.items():
        act = bpy.data.actions[name]
        curves = {}
        for layer in act.layers:
            for strip in layer.strips:
                for bag in strip.channelbags:
                    for fc in bag.fcurves:
                        curves[fc.data_path, fc.array_index] = fc
        for s in "lr":
            th, ca, ft = (f"{b}_{s}" for b in LEG)
            up = rig.data.bones[th].parent.name
            l1 = (rest[ca].translation - rest[th].translation).length
            l2 = (rest[ft].translation - rest[ca].translation).length
            quats = {th: [], ca: [], ft: []}
            for r in rows:
                hip, knee, ank = (r[b].translation for b in (th, ca, ft))
                to = ank - hip
                d = max(abs(l1 - l2) + 1e-4, min(to.length, l1 + l2 - 1e-4))
                n = to.normalized()
                pole = (knee - hip) - n * (knee - hip).dot(n)
                if pole.length < 1e-4:  # a straight leg: the knee points where the thigh's front does
                    pole = r[th].to_3x3() @ (rest[th].to_3x3().inverted() @ FRONT)
                    pole -= n * pole.dot(n)
                pole.normalize()
                a = (l1 * l1 - l2 * l2 + d * d) / (2 * d)
                k = hip + n * a + pole * math.sqrt(max(0.0, l1 * l1 - a * a))
                e = hip + n * d
                miss = max(miss, (e - ank).length)
                new = {}
                for b, p, q0, q1 in ((th, hip, knee - hip, k - hip), (ca, k, ank - knee, e - k)):
                    rot = q0.rotation_difference(q1).to_matrix() @ r[b].to_3x3()
                    new[b] = Matrix.Translation(p) @ rot.to_4x4()
                new[ft] = Matrix.Translation(e) @ r[ft].to_3x3().to_4x4()
                for b, pm, pn in ((th, r[f"up_{s}"], up), (ca, new[th], th), (ft, new[ca], ca)):
                    basis = (pm @ rest[pn].inverted() @ rest[b]).inverted() @ new[b]
                    q = basis.to_quaternion()
                    if quats[b] and quats[b][-1].dot(q) < 0:
                        q.negate()
                    quats[b].append(q)
            for b, qs in quats.items():
                for i in range(4):
                    fc = curves[f'pose.bones["{b}"].rotation_quaternion', i]
                    fc.keyframe_points.clear()
                    fc.keyframe_points.add(len(qs))
                    fc.keyframe_points.foreach_set("co", [x for j, q in enumerate(qs) for x in (f0 + j, q[i])])
                    for kp in fc.keyframe_points:
                        kp.interpolation = "LINEAR"
                    fc.update()
    return miss


class Kit:
    """Collects a frame's shells per bone and builds the meshes."""

    def __init__(self, rig, prefix, palette):
        self.rig = rig
        self.prefix = prefix
        self.pal = palette  # zone -> dict(color, rough, metal, wear, emit, strength, pattern)
        self.zones = list(palette)
        self.rest = {b.name: (b.head_local.copy(), b.tail_local.copy()) for b in rig.data.bones}
        self.parts = []  # (verts, faces, crest flags per vertex, bone, zone, lod0_only, tone)
        self.rng = np.random.default_rng(7)
        self.head_top = None

    # -------------------------------------------------------------------------------------------- frames
    def head(self, bone):
        return self.rest[bone][0].copy()

    def tail(self, bone):
        return self.rest[bone][1].copy()

    def length(self, bone):
        h, t = self.rest[bone]
        return (t - h).length

    def bone_frame(self, bone, ref=FRONT, at=0.0):
        """Origin at the bone's head (plus `at` along it); axes: along the bone, `ref` made square to it (front
        by default), and their cross product (up on a left arm and hand, outward on a left leg)."""
        h, t = self.rest[bone]
        a = (t - h).normalized()
        f = (ref - a * ref.dot(a)).normalized()
        return Frame(h + a * at, a, f, f.cross(a))

    # -------------------------------------------------------------------------------------------- parts
    def add(self, shape, bone, zone, lod1=True, mirror=True):
        """A shell on `bone` in `zone`. Left-side bones (`_l`) also get the mirrored copy on the `_r` bone unless
        `mirror` is False. `lod1=False` drops it from the distant mesh."""
        assert zone in self.pal, zone
        assert bone in self.rest, bone
        vary = self.pal[zone].get("vary", 0.07)
        tone = 1.0 + float(self.rng.uniform(-vary, vary))
        self.parts.append((*shape.data(), bone, zone, not lod1, tone))
        if mirror and bone.endswith("_l"):
            self.parts.append((*shape.mirrored().data(), bone[:-2] + "_r", zone, not lod1, tone))
        return shape

    def add_sym(self, shape, bone, zone, lod1=True):
        """A shell and its mirror image on one (centre) bone."""
        self.add(shape, bone, zone, lod1, mirror=False)
        self.add(shape.mirrored(), bone, zone, lod1, mirror=False)

    def add_r(self, shape_left, bone_l, zone, lod1=True):
        """A right-side-only part drawn on the left side (mirrored onto the `_r` bone)."""
        self.parts.append((*shape_left.mirrored().data(), bone_l[:-2] + "_r", zone, not lod1, 1.0))

    # -------------------------------------------------------------------------------------------- hands
    def hand(self, z_palm, z_back, z_finger, z_knuckle, width=1.0, back_plate=True):
        """A five-finger rigid hand on the left hand's bones (mirrored): a palm heel on `hand`, a knuckle slab on
        each metacarpal (so the palm cups as the game poses it), one segment per phalanx with a joint barrel."""
        hb = "hand_l"
        F = self.bone_frame(hb, ref=FRONT)
        # The hand's frame: along the hand, front = the thumb side, up = the back of the hand (T-pose, palm down).
        t = 0.5 + 0.5 * width  # thickness grows half as fast as the width
        heel = loft(F, [(-0.012, crect(0.038 * width, 0.016 * t, 0.008, 0.006, 0.0)),
                        (0.030, crect(0.044 * width, 0.017 * t, 0.009, 0.006, 0.0))], bevel=0.004, segs=2)
        self.add(heel, hb, z_palm)
        if back_plate:
            plate = loft(F, [(-0.004, crect(0.034 * width, 0.004, 0.003, 0.006, 0.018 * t)),
                             (0.034, crect(0.040 * width, 0.004, 0.003, 0.006, 0.019 * t))], bevel=0.0025,
                         segs=2)
            self.add(plate, hb, z_back)
        # The wrist joint.
        self.add(sphere(self.head(hb), 0.024 * t, 12, 8), hb, z_knuckle)
        for f, w in (("index", 0.0095), ("middle", 0.0100), ("ring", 0.0095), ("pinky", 0.0085)):
            mb = f"{f}_metacarpal_l"
            L = self.length(mb)
            G = self.bone_frame(mb, ref=FRONT)
            slab = loft(G, [(L * 0.25, crect(w * width, 0.0145 * t, 0.004, 0.0, 0.001)),
                            (L * 1.0 - 0.002, crect(w * width, 0.0135 * t, 0.004, 0.0, 0.002))], bevel=0.003,
                        segs=2)
            self.add(slab, mb, z_palm)
            if back_plate:
                cap = box(G, (L * 0.86, 0.0, 0.0135 * t), (L * 0.13, w * width * 0.9, 0.0035), bevel=0.002)
                self.add(cap, mb, z_back, lod1=False)
            self.phalanges(f, w * 0.92, z_finger, z_knuckle, width)
        # Thumb: thenar block on thumb_01, two segments.
        self.phalanges("thumb", 0.0105, z_finger, z_knuckle, width, thumb=True)

    def phalanges(self, f, w, z_finger, z_knuckle, width, thumb=False):
        names = [f"{f}_01_l", f"{f}_02_l", f"{f}_03_l"]
        for k, b in enumerate(names):
            L = self.length(b)
            G = self.bone_frame(b, ref=FRONT)
            hw = w * width * (1.0 - 0.08 * k)
            hh = 0.0105 * width * (1.0 - 0.07 * k) * (1.25 if thumb and k == 0 else 1.0)
            hw = hw * (1.35 if thumb and k == 0 else 1.0)
            a0 = 0.006 if k else 0.008
            a1 = L - (0.004 if k < 2 else -0.004)
            tip = 0.75 if k == 2 else 0.95
            seg = loft(G, [(a0, crect(hw, hh, 0.0, 0.0, 0.001)),
                           (a1, crect(hw * tip, hh * tip, 0.0, 0.0, 0.0015))],
                       bevel=min(hw, hh) * 0.4, segs=1)
            self.add(seg, b, z_finger)
            # The joint barrel at the segment's base (across the finger, along the hand's thumb axis).
            J = Frame(self.head(b), G.a[1], G.a[0], G.a[2])
            self.add(cyl(J, -hw * 0.92, hw * 0.92, hh * 0.78, 8), b, z_knuckle, lod1=(k == 0))

    # -------------------------------------------------------------------------------------------- the mesh
    def build_mesh(self, name, keep=None):
        """One mesh from the collected parts (`keep(bone, lod0_only)` filters), with face attributes `zone` and
        `lod0_only`, the point attribute `crest`, one vertex group per bone (weight 1)."""
        verts, faces, zone, crest, drop, vbone, tones = [], [], [], [], [], [], []
        bones = [b.name for b in self.rig.data.bones]
        for pv, pf, pe, bone, z, lod0_only, tone in self.parts:
            if keep and not keep(bone, lod0_only):
                continue
            off = len(verts)
            verts += pv
            faces += [[off + i for i in f] for f in pf]
            zone += [self.zones.index(z)] * len(pf)
            crest += pe
            drop += [int(lod0_only)] * len(pf)
            tones += [tone] * len(pf)
            vbone += [bones.index(bone)] * len(pv)
        me = bpy.data.meshes.new(name)
        me.from_pydata(verts, [], faces)
        me.update()
        for nm, vals, typ in (("zone", zone, "INT"), ("lod0_only", drop, "INT")):
            a = me.attributes.new(nm, typ, "FACE")
            a.data.foreach_set("value", vals)
        a = me.attributes.new("crest", "FLOAT", "POINT")
        a.data.foreach_set("value", [float(c) for c in crest])
        a = me.attributes.new("tone", "FLOAT", "FACE")
        a.data.foreach_set("value", tones)
        ob = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(ob)
        vb = np.array(vbone)
        for bi in np.unique(vb):
            vg = ob.vertex_groups.new(name=bones[bi])
            vg.add([int(i) for i in np.nonzero(vb == bi)[0]], 1.0, "REPLACE")
        return ob


# ================================================================================================ mesh passes
def activate(objs, active=None):
    bpy.ops.object.mode_set(mode="OBJECT") if bpy.context.object and bpy.context.object.mode != "OBJECT" else None
    for o in bpy.context.view_layer.objects:
        o.select_set(o in objs)
    bpy.context.view_layer.objects.active = active or objs[0]


def tris(ob):
    me = ob.data
    me.calc_loop_triangles()
    return len(me.loop_triangles)


def triangulate(ob):
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.triangulate(bm, faces=bm.faces[:], quad_method="BEAUTY", ngon_method="BEAUTY")
    bm.to_mesh(ob.data)
    bm.free()


def normals(ob, angle=50.0):
    """Smooth with sharp edges past `angle`, then weighted normals (big flat faces stay flat, the bevels round)."""
    me = ob.data
    me.shade_smooth()
    me.set_sharp_from_angle(angle=math.radians(angle))
    md = ob.modifiers.new("wn", "WEIGHTED_NORMAL")
    md.keep_sharp = True
    md.weight = 50
    md.mode = "FACE_AREA"
    activate([ob])
    bpy.ops.object.modifier_apply(modifier=md.name)


def uv_atlas(ob, weights=None, margin=0.003, angle=62.0):
    """Smart-projected islands packed into one atlas ('atlas'); faces on bones in `weights` get that much more
    texel density."""
    me = ob.data
    for u in list(me.uv_layers):
        me.uv_layers.remove(u)
    me.uv_layers.new(name="atlas")
    activate([ob])
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    try:
        bpy.ops.uv.smart_project(angle_limit=math.radians(angle), island_margin=margin, area_weight=0.0,
                                 correct_aspect=True, scale_to_bounds=False)
    except TypeError:
        bpy.ops.uv.smart_project(angle_limit=math.radians(angle), island_margin=margin)
    bpy.ops.object.mode_set(mode="OBJECT")
    if weights:
        # Scale the islands of the favoured bones' faces about their own centre before packing.
        groups = {vg.index: vg.name for vg in ob.vertex_groups}
        vbone = np.zeros(len(me.vertices), dtype=np.int32)
        for v in me.vertices:
            vbone[v.index] = v.groups[0].group if v.groups else -1
        uv = me.uv_layers["atlas"].uv
        arr = np.empty(len(uv) * 2, dtype=np.float32)
        uv.foreach_get("vector", arr)
        arr = arr.reshape(-1, 2)
        lv = np.empty(len(me.loops), dtype=np.int32)
        me.loops.foreach_get("vertex_index", lv)
        for bone, k in weights.items():
            gi = [i for i, n in groups.items() if n == bone]
            if not gi:
                continue
            sel = vbone[lv] == gi[0]
            if sel.any():
                c = arr[sel].mean(axis=0)
                arr[sel] = c + (arr[sel] - c) * math.sqrt(k)
        uv.foreach_set("vector", arr.ravel())
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.select_all(action="SELECT")
    done = False
    for kw in (dict(rotate=True, margin=margin, shape_method="CONCAVE", scale=True),
               dict(rotate=True, margin=margin)):
        try:
            bpy.ops.uv.pack_islands(**kw)
            done = True
            break
        except TypeError:
            continue
    if not done:
        bpy.ops.uv.pack_islands()
    bpy.ops.object.mode_set(mode="OBJECT")


def lod1_from(lod0, name, target):
    """The distant mesh: the details flagged lod0_only dropped, the rest collapsed to about `target` triangles
    (each shell stays on its one bone)."""
    ob = lod0.copy()
    ob.data = lod0.data.copy()
    ob.name = ob.data.name = name
    bpy.context.scene.collection.objects.link(ob)
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    lay = bm.faces.layers.int.get("lod0_only")
    bmesh.ops.delete(bm, geom=[f for f in bm.faces if f[lay]], context="FACES")
    bm.to_mesh(ob.data)
    bm.free()
    triangulate(ob)
    n = tris(ob)
    if n > target:
        md = ob.modifiers.new("decimate", "DECIMATE")
        md.ratio = target / n
        md.use_collapse_triangulate = True
        activate([ob])
        bpy.ops.object.modifier_apply(modifier=md.name)
    return ob


# ================================================================================================ paint
def paint_attributes(ob, pal, zones):
    """Per-corner colour attributes from the zones: `paint` (base colour), `props` (roughness, metallic, wear,
    bevel crest), `emit` (emissive colour, pattern flag)."""
    me = ob.data
    nf = len(me.polygons)
    zone = np.empty(nf, dtype=np.int32)
    me.attributes["zone"].data.foreach_get("value", zone)
    crest = np.empty(len(me.vertices), dtype=np.float32)
    me.attributes["crest"].data.foreach_get("value", crest)
    tone = np.ones(nf, dtype=np.float32)
    if me.attributes.get("tone"):
        me.attributes["tone"].data.foreach_get("value", tone)
    lv = np.empty(len(me.loops), dtype=np.int32)
    me.loops.foreach_get("vertex_index", lv)
    ls = np.empty(nf, dtype=np.int32)
    lt = np.empty(nf, dtype=np.int32)
    me.polygons.foreach_get("loop_start", ls)
    me.polygons.foreach_get("loop_total", lt)
    face_of_loop = np.repeat(np.arange(nf), lt)
    tabs = {"paint": [], "props": [], "emit": []}
    for z in zones:
        p = pal[z]
        tabs["paint"].append((*p["color"], 1.0))
        tabs["props"].append((p.get("rough", 0.6), p.get("metal", 0.0), p.get("wear", 0.3), 0.0))
        e = p.get("emit") or (0.0, 0.0, 0.0)
        tabs["emit"].append((*e, float(p.get("pattern", 0))))
    for nm, tab in tabs.items():
        t = np.array(tab, dtype=np.float32)
        vals = t[zone[face_of_loop]]
        if nm == "props":
            vals[:, 3] = crest[lv]
        if nm == "paint":
            vals[:, :3] *= tone[face_of_loop][:, None]
        a = me.color_attributes.get(nm) or me.color_attributes.new(nm, "FLOAT_COLOR", "CORNER")
        a.data.foreach_set("color", vals.ravel())


class Nodes:
    """A small helper for building shader node trees."""

    def __init__(self, nt):
        self.nt = nt

    def node(self, kind, **kw):
        n = self.nt.nodes.new(kind)
        for k, v in kw.items():
            setattr(n, k, v)
        return n

    def link(self, a, b):
        self.nt.links.new(a, b)

    def _in(self, sock, v):
        if isinstance(v, (int, float)):
            sock.default_value = v
        elif isinstance(v, tuple):
            sock.default_value = v
        else:
            self.link(v, sock)

    def math(self, op, a, b=0.0, clamp=False):
        n = self.node("ShaderNodeMath", operation=op, use_clamp=clamp)
        self._in(n.inputs[0], a)
        self._in(n.inputs[1], b)
        return n.outputs[0]

    def mix(self, fac, a, b, blend="MIX"):
        n = self.node("ShaderNodeMix", data_type="RGBA", blend_type=blend)
        n.clamp_factor = True
        ins = {(s.name, s.type): s for s in reversed(list(n.inputs))}
        self._in(ins[("Factor", "VALUE")], fac)
        self._in(ins[("A", "RGBA")], a)
        self._in(ins[("B", "RGBA")], b)
        return next(s for s in n.outputs if s.type == "RGBA")

    def mulc(self, col, f):
        """A colour times a scalar."""
        return self.mix(1.0, col, self.gray(f), "MULTIPLY")

    def gray(self, f):
        n = self.node("ShaderNodeCombineColor")
        for i in range(3):
            self._in(n.inputs[i], f)
        return n.outputs[0]

    def rgb(self, r, g, b):
        n = self.node("ShaderNodeCombineColor")
        for i, v in enumerate((r, g, b)):
            self._in(n.inputs[i], v)
        return n.outputs[0]

    def sep(self, col):
        n = self.node("ShaderNodeSeparateColor")
        self._in(n.inputs[0], col)
        return n.outputs

    def smooth(self, e0, e1, x):
        n = self.node("ShaderNodeMapRange", interpolation_type="SMOOTHSTEP")
        self._in(n.inputs["Value"], x)
        n.inputs["From Min"].default_value = e0
        n.inputs["From Max"].default_value = e1
        return n.outputs["Result"]


def paint_nodes(mat, ao_img, look):
    """The painted finish as node outputs for the bake: (albedo, orm, emissive). `look` tunes it per frame."""
    nt = mat.node_tree
    N = Nodes(nt)
    paint = N.node("ShaderNodeVertexColor", layer_name="paint").outputs["Color"]
    props_n = N.node("ShaderNodeVertexColor", layer_name="props")
    emit_n = N.node("ShaderNodeVertexColor", layer_name="emit")
    rough, metal, wear = N.sep(props_n.outputs["Color"])[0:3]
    edge = props_n.outputs["Alpha"]
    pattern = emit_n.outputs["Alpha"]
    tc = N.node("ShaderNodeTexCoord").outputs["Object"]
    pos = N.node("ShaderNodeSeparateXYZ")
    N.link(tc, pos.inputs[0])
    px, py, pz = pos.outputs
    geo = N.node("ShaderNodeNewGeometry")
    nrm = N.node("ShaderNodeSeparateXYZ")
    N.link(geo.outputs["Normal"], nrm.inputs[0])
    uvn = N.node("ShaderNodeUVMap", uv_map="atlas").outputs[0]
    ao_t = N.node("ShaderNodeTexImage", image=ao_img)
    ao_t.interpolation = "Linear"
    N.link(uvn, ao_t.inputs[0])
    ao = N.sep(ao_t.outputs["Color"])[0]
    if look.get("ink_skip"):
        # Between these |x| the shoulder block touches the chest, but only in the rest pose: no shadow or dirt there.
        a, b = look["ink_skip"]
        ax_ = N.math("ABSOLUTE", px)
        in_ = N.math("MULTIPLY", N.math("GREATER_THAN", ax_, a), N.math("LESS_THAN", ax_, b))
        in_ = N.math("MULTIPLY", in_, N.math("GREATER_THAN", pz, 1.2))
        ao = N.math("ADD", ao, N.math("MULTIPLY", N.math("SUBTRACT", 1.0, ao), N.math("MULTIPLY", in_, 0.85)))

    # Brushy multiply: the painted wear texture, box-projected.
    mp = N.node("ShaderNodeMapping")
    N.link(tc, mp.inputs[0])
    mp.inputs["Scale"].default_value = (look.get("brush_scale", 2.6),) * 3
    brush_t = N.node("ShaderNodeTexImage", image=bpy.data.images.load(str(WORN_PAINT), check_existing=True),
                     projection="BOX")
    brush_t.projection_blend = 0.35
    brush_t.image.colorspace_settings.name = "Non-Color"
    N.link(mp.outputs[0], brush_t.inputs[0])
    brush = N.sep(brush_t.outputs["Color"])[0]

    # Noises for chips and grime.
    def noise(scale, detail=3.0, rough_=0.6):
        n = N.node("ShaderNodeTexNoise")
        N.link(tc, n.inputs["Vector"])
        n.inputs["Scale"].default_value = scale
        n.inputs["Detail"].default_value = detail
        n.inputs["Roughness"].default_value = rough_
        return n.outputs["Fac"]

    chip_noise = noise(look.get("chip_scale", 38.0), 4.0, 0.65)
    blot = noise(4.0, 2.0, 0.5)
    big = noise(1.6, 2.0, 0.5)

    base = paint
    # Hazard stripes on pattern zones: diagonal bands (mirrored across the body).
    if look.get("stripes", True):
        s = N.math("MULTIPLY", N.math("ADD", N.math("ABSOLUTE", px), pz), 1.0 / look.get("stripe_m", 0.05))
        band = N.math("GREATER_THAN", N.math("FRACT", s), 0.5)
        fac = N.math("MULTIPLY", band, N.math("GREATER_THAN", pattern, 0.5))
        base = N.mix(fac, base, look.get("stripe_color", (0.03, 0.03, 0.035, 1.0)))
    # Painted marks (`decals`): pictures with alpha laid on the outside of both sides of the body, placed by their
    # centre and size in (front, up) on the rest pose, on faces turned outward beyond `x_min`, between heights `z`.
    for dc in look.get("decals", ()):
        (cf, cz), (sf, sz) = dc["center"], dc["size"]
        cv = N.node("ShaderNodeCombineXYZ")
        N.link(N.math("ADD", N.math("DIVIDE", N.math("SUBTRACT", N.math("MULTIPLY", py, -1.0), cf), sf), 0.5),
               cv.inputs[0])
        N.link(N.math("ADD", N.math("DIVIDE", N.math("SUBTRACT", pz, cz), sz), 0.5), cv.inputs[1])
        dt = N.node("ShaderNodeTexImage", image=bpy.data.images.load(dc["image"], check_existing=True))
        dt.extension = "CLIP"
        N.link(cv.outputs[0], dt.inputs[0])
        on = N.math("MULTIPLY", N.math("GREATER_THAN", N.math("ABSOLUTE", px), dc["x_min"]),
                    N.math("GREATER_THAN", N.math("MULTIPLY", nrm.outputs[0], N.math("SIGN", px)), 0.45))
        on = N.math("MULTIPLY", on, N.math("MULTIPLY", N.math("GREATER_THAN", pz, dc["z"][0]),
                                           N.math("LESS_THAN", pz, dc["z"][1])))
        # only on light paint: a dark or grey part under the mark keeps its colour
        on = N.math("MULTIPLY", on, N.math("GREATER_THAN", N.sep(paint)[0], 0.5))
        base = N.mix(N.math("MULTIPLY", on, dt.outputs["Alpha"]), base, dt.outputs["Color"])
    # Detail sheets (`sheets`, opt-in): painted views laid on the surface by the way it faces. See `sheet_layers`.
    height = None
    cloth = 0.0
    if look.get("sheets"):
        base, height, cloth = sheet_layers(N, look, base, paint, pattern, (px, py, pz), nrm.outputs)
    # Brush strokes: +-18 % around the texture's mid grey.
    bmul = N.math("ADD", 1.0, N.math("MULTIPLY", N.math("SUBTRACT", brush, 0.78), look.get("brush", 0.7)))
    base = N.mulc(base, bmul)
    # Large soft blotches of tone (value variation over the plates).
    tone_v = N.math("ADD", N.math("MULTIPLY", blot, look.get("blot", 0.16)), N.math("MULTIPLY", big, 0.1))
    base = N.mulc(base, N.math("ADD", 0.92 - look.get("blot", 0.16) / 2, tone_v))
    # Top-lit: faces toward the sky a touch lighter, toward the floor darker (painted, not lit).
    lit = N.math("ADD", look.get("lit_base", 0.88), N.math("MULTIPLY", N.math("ADD", nrm.outputs[2], 1.0),
                                                           look.get("lit_gain", 0.08)))
    base = N.mulc(base, lit)
    # Ambient occlusion in the creases.
    aof = N.math("ADD", look.get("ao_floor", 0.5), N.math("MULTIPLY", ao, 1.0 - look.get("ao_floor", 0.5)))
    base = N.mulc(base, aof)
    # Edge highlights along the bevel crests (stronger on top-facing edges): the base lightened in its own hue.
    edge = N.math("POWER", edge, look.get("edge_power", 1.6))
    e_gain = N.math("MULTIPLY", edge, N.math("ADD", look.get("edge", 0.55),
                                             N.math("MULTIPLY", nrm.outputs[2], 0.12)))
    light = N.mix(1.0, N.mulc(base, look.get("edge_lift", 1.9)), look.get("edge_color", (0.04, 0.04, 0.035, 1.0)),
                  "ADD")
    base = N.mix(N.math("MINIMUM", e_gain, 1.0), base, light)
    # Chipped paint: on the edges, and a few on the faces; zones without wear keep clean.
    # Chips show dark metal, with a lighter rim of worn paint round them.
    chip_e = N.math("MULTIPLY", edge, N.math("LESS_THAN", chip_noise, N.math("MULTIPLY", wear, 1.05)))
    chip_f = N.math("LESS_THAN", chip_noise, N.math("MULTIPLY", wear, 0.42))
    chip = N.math("MAXIMUM", chip_e, chip_f)
    rim_e = N.math("MULTIPLY", N.math("MINIMUM", N.math("ADD", edge, 0.25), 1.0),
                   N.math("LESS_THAN", chip_noise, N.math("ADD", N.math("MULTIPLY", wear, 1.05), 0.07)))
    rim = N.math("MULTIPLY", N.math("SUBTRACT", rim_e, chip), look.get("chip_rim", 0.55))
    base = N.mix(N.math("MAXIMUM", rim, 0.0), base, N.mulc(base, 1.7))
    base = N.mix(N.math("MULTIPLY", chip, 0.9), base, look.get("chip_color", (0.05, 0.05, 0.05, 1.0)))
    # Rust spreading in from the edges (a scrap frame, `rust_edge`: the band's reach in metres): how near an edge
    # comes from the Bevel node's rounded normal, broken up by noise, more toward the feet, in two rust tones. Zones
    # without wear stay clean.
    rust_mask = None
    if look.get("rust_edge", 0.0) > 0:
        bev = N.node("ShaderNodeBevel")
        bev.samples = 8
        bev.inputs["Radius"].default_value = look["rust_edge"]
        dot = N.node("ShaderNodeVectorMath", operation="DOT_PRODUCT")
        N.link(bev.outputs["Normal"], dot.inputs[0])
        N.link(geo.outputs["Normal"], dot.inputs[1])
        near = N.math("SUBTRACT", 1.0, dot.outputs["Value"])
        rn = noise(look.get("rust_scale", 9.0), 4.0, 0.7)
        amt = N.math("ADD", N.math("MULTIPLY", near, look.get("rust_gain", 8.0)),
                     N.math("MULTIPLY", N.math("SUBTRACT", rn, 0.5), look.get("rust_breakup", 1.6)))
        low_r = N.math("SUBTRACT", 1.0, N.smooth(0.05, look.get("dirt_height", 0.4), pz))
        amt = N.math("ADD", amt, N.math("MULTIPLY", low_r, look.get("rust_low", 0.35)))
        amt = N.math("ADD", amt, N.math("MULTIPLY", N.math("SUBTRACT", 0.5, blot), look.get("rust_blot", 0.5)))
        amt = N.math("MULTIPLY", amt, N.math("MINIMUM", N.math("MULTIPLY", wear, 1.7), 1.0))
        rust_mask = N.smooth(0.45, 0.62, amt)
        tone_r = noise(5.0, 3.0, 0.6)
        rcol = N.mix(N.smooth(0.35, 0.65, tone_r), look.get("rust_dark", (0.1, 0.035, 0.014, 1.0)),
                     look.get("rust_light", (0.3, 0.11, 0.035, 1.0)))
        base = N.mix(rust_mask, base, rcol)
    # Rust streaks: thin vertical runs (a noise stretched along Z), where the paint wears.
    if look.get("rust", 0.0) > 0:
        sm = N.node("ShaderNodeMapping")
        N.link(tc, sm.inputs[0])
        sm.inputs["Scale"].default_value = (70.0, 70.0, 6.0)
        sn = N.node("ShaderNodeTexNoise")
        N.link(sm.outputs[0], sn.inputs["Vector"])
        sn.inputs["Scale"].default_value = 1.0
        sn.inputs["Detail"].default_value = 2.0
        streak = N.math("MULTIPLY", N.smooth(0.58, 0.74, sn.outputs["Fac"]), N.smooth(0.45, 0.7, blot))
        streak = N.math("MULTIPLY", streak, N.math("MULTIPLY", wear, look.get("rust", 0.0) * 3.0))
        base = N.mix(N.math("MINIMUM", streak, 0.6), base,
                     N.mix(1.0, base, look.get("stain_color", (0.30, 0.17, 0.08, 1.0)), "MULTIPLY"))
    # Rust or dust: a warm stain near the chips and toward the feet.
    low = N.math("SUBTRACT", 1.0, N.smooth(0.02, look.get("dirt_height", 0.4), pz))
    stain = N.math("MULTIPLY", N.math("ADD", N.math("MULTIPLY", low, 0.6),
                                      N.math("MULTIPLY", chip_e, 0.25)), N.math("MULTIPLY", wear, 1.5))
    stain = N.math("MULTIPLY", stain, N.smooth(0.35, 0.75, blot))
    base = N.mix(N.math("MINIMUM", stain, look.get("stain_max", 0.45)), base,
                 N.mix(1.0, base, look.get("stain_color", (0.30, 0.17, 0.08, 1.0)), "MULTIPLY"))
    if height is not None:
        base, height, rough = surface_detail(N, look, base, height, rough, cloth, wear, ao, noise, (px, py, pz),
                                             nrm.outputs, tc)
    # The whole paint a little lighter or darker (linear; DIRECTION_LOG 33: the player robots read too dark in the
    # maps' light, so their paint is 1.5x).
    if look.get("paint_gain", 1.0) != 1.0:
        base = N.mulc(base, look["paint_gain"])

    # ORM: roughness with a little noise, metal (chips show metal on painted zones; a rusty frame's chips are rust:
    # `chip_metal`, `chip_rough`), capped at `metal_max` (DIRECTION_LOG 33: 0.45, so gunmetal reads as painted metal
    # under the game's sky light rather than going dark), and the occlusion `orm_ao` = (a, b): a + b x AO. The AO is
    # baked once: it is in the base colour already (`ao_floor`), so the occlusion map stays white by default (Bevy
    # would darken the sky light in the creases a second time).
    r = N.math("ADD", rough, N.math("MULTIPLY", N.math("SUBTRACT", brush, 0.78), look.get("brush_rough", 0.25)))
    r = N.math("ADD", r, N.math("MULTIPLY", chip, look.get("chip_rough", -0.12)))
    if rust_mask is not None:
        r = N.math("ADD", r, N.math("MULTIPLY", rust_mask, 0.22))
    r = N.math("MAXIMUM", N.math("MINIMUM", r, 1.0), 0.18)
    m = N.math("MAXIMUM", metal, N.math("MULTIPLY", chip, look.get("chip_metal", 0.5)))
    if rust_mask is not None:
        m = N.math("ADD", N.math("MULTIPLY", m, N.math("SUBTRACT", 1.0, rust_mask)), N.math("MULTIPLY", rust_mask, 0.1))
    m = N.math("MINIMUM", m, look.get("metal_max", 0.45))
    oa, ob = look.get("orm_ao", (1.0, 0.0))
    o = N.math("ADD", oa, N.math("MULTIPLY", ao, ob))
    orm = N.rgb(o, r, m)
    emissive = emit_n.outputs["Color"]
    look["_height"] = height
    return base, orm, emissive


def sheet_layers(N, look, base, paint, pattern, pos, nrm):
    """Lays the LOOK's `sheets` on: dicts of `image`, `height` (its relief map, mid grey = level), `depth` (metres from
    mid grey to white), `face` ("side", "side_l", "back", "front", "top"), `u` and `v` (the ranges the picture spans
    in metres), `on` ("plate": hard paint whose red lies in one of the LOOK's `plate_red` ranges, by default the light one; "cloth": zones of pattern 2, which the sheet covers whole), and an
    optional `within` = (axis, lo, hi) on the absolute coordinate. Returns the colour, the height (m) and the cloth
    mask."""
    px, py, pz = pos
    front = N.math("MULTIPLY", py, -1.0)
    left = N.math("MULTIPLY", px, -1.0)
    ax, ay, az = (N.math("ABSOLUTE", c) for c in nrm)
    coords = {"side": (front, pz), "side_l": (front, pz), "back": (left, pz), "front": (px, pz), "top": (left, front)}
    facing = {"side": N.math("MULTIPLY", nrm[0], -1.0), "side_l": nrm[0], "back": nrm[1],
              "front": N.math("MULTIPLY", nrm[1], -1.0), "top": nrm[2]}
    is_cloth = N.math("COMPARE", pattern, 2.0)
    is_cloth.node.inputs[2].default_value = 0.1
    red = N.sep(paint)[0]
    plate = 0.0
    for lo, hi in look.get("plate_red", ((0.5, 9.0),)):
        plate = N.math("ADD", plate, N.math("MULTIPLY", N.math("GREATER_THAN", red, lo), N.math("LESS_THAN", red, hi)))
    plate = N.math("MULTIPLY", plate, N.math("LESS_THAN", pattern, 0.5))
    height = 0.0
    for sh in look["sheets"]:
        u, v = coords[sh["face"]]
        cv = N.node("ShaderNodeCombineXYZ")
        for i, (c, (lo, hi)) in enumerate(((u, sh["u"]), (v, sh["v"]))):
            t = N.math("DIVIDE", N.math("SUBTRACT", c, lo), hi - lo)
            N.link(N.math("MINIMUM", N.math("MAXIMUM", t, 0.001), 0.999) if sh["on"] == "cloth" else t, cv.inputs[i])
        tex = []
        for key, cs in (("image", "sRGB"), ("height", "Non-Color")):
            t = N.node("ShaderNodeTexImage", image=bpy.data.images.load(sh[key], check_existing=True))
            t.image.colorspace_settings.name = cs
            t.extension = "CLIP"
            t.interpolation = "Cubic"
            N.link(cv.outputs[0], t.inputs[0])
            tex.append(t)
        if sh["on"] == "cloth":
            # the sides where the cloth faces sideways, the back sheet everywhere else
            w = N.smooth(0.62, 0.78, ax)
            w = w if sh["face"].startswith("side") else 1.0
            w = N.math("MULTIPLY", is_cloth, w)
            col_f = w
        else:
            w = N.math("MULTIPLY", plate, N.smooth(0.52, 0.70, facing[sh["face"]]))
            col_f = N.math("MULTIPLY", w, tex[0].outputs["Alpha"])
        if sh.get("within"):
            axis, lo, hi = sh["within"]
            c = N.math("ABSOLUTE", pos[axis])
            inside = N.math("MULTIPLY", N.math("GREATER_THAN", c, lo), N.math("LESS_THAN", c, hi))
            w, col_f = N.math("MULTIPLY", w, inside), N.math("MULTIPLY", col_f, inside)
        base = N.mix(col_f, base, tex[0].outputs["Color"])
        hv = N.math("MULTIPLY", N.math("SUBTRACT", N.sep(tex[1].outputs["Color"])[0], 0.5), 2.0 * sh["depth"])
        if sh["on"] == "plate":
            hv = N.math("MULTIPLY", hv, N.math("GREATER_THAN", tex[0].outputs["Alpha"], 0.02))
        # the cloth sheets replace each other; the plates' lines add up
        height = (N.math("ADD", N.math("MULTIPLY", height, N.math("SUBTRACT", 1.0, w)), N.math("MULTIPLY", hv, w))
                  if sh["on"] == "cloth" else N.math("ADD", height, N.math("MULTIPLY", hv, w)))
    return base, height, is_cloth


def surface_detail(N, look, base, height, rough, cloth, wear, ao, noise, pos, nrm, tc):
    """The fine finish of a frame with sheets: ink-dark creases, bare broken edges, scratches, runs of dirt, warm and
    cool drifts in the paint, and the relief that goes with them. Zones by pattern: 2 the pack's cloth, 3 webbing,
    4 leather, else hard."""
    pattern = N.node("ShaderNodeVertexColor", layer_name="emit").outputs["Alpha"]

    def is_(v):
        c = N.math("COMPARE", pattern, float(v))
        c.node.inputs[2].default_value = 0.1
        return c

    web, leather = is_(3), is_(4)
    hard = N.math("LESS_THAN", pattern, 0.5)
    worn = N.math("MINIMUM", N.math("MULTIPLY", wear, 3.0), 1.0)

    def ao_node(dist, inside):
        n = N.node("ShaderNodeAmbientOcclusion", samples=12, inside=inside, only_local=True)
        n.inputs["Distance"].default_value = dist
        return n.outputs["AO"]

    def stretched(scale, detail=2.0):
        m = N.node("ShaderNodeMapping")
        N.link(tc, m.inputs[0])
        m.inputs["Scale"].default_value = scale
        n = N.node("ShaderNodeTexNoise")
        N.link(m.outputs[0], n.inputs["Vector"])
        n.inputs["Scale"].default_value = 1.0
        n.inputs["Detail"].default_value = detail
        return n.outputs["Fac"]

    def convex(radius):
        """How sharply the surface turns there (0 flat, 1 a hard corner), without the creases. The inside-out
        occlusion trick does not work here: the shells sit inside one another."""
        n = N.node("ShaderNodeBevel", samples=8)
        n.inputs["Radius"].default_value = radius
        g = N.node("ShaderNodeNewGeometry")
        dot = N.node("ShaderNodeVectorMath", operation="DOT_PRODUCT")
        N.link(n.outputs[0], dot.inputs[0])
        N.link(g.outputs["Normal"], dot.inputs[1])
        turn = N.smooth(0.995, 0.86, dot.outputs["Value"])
        return N.math("MULTIPLY", turn, N.smooth(0.55, 0.85, ao_node(0.006, False)))

    pos_x, _, pos_z = pos
    # Warm and cool drifts, a touch of mauve on what faces down: the picture's painted shading.
    drift = noise(5.5, 3.0, 0.55)
    base = N.mix(N.math("MULTIPLY", hard, N.smooth(0.50, 0.68, drift)), base,
                 N.mix(1.0, base, (1.0, 0.93, 0.83, 1.0), "MULTIPLY"))
    base = N.mix(N.math("MULTIPLY", hard, N.smooth(0.52, 0.34, drift)), base,
                 N.mix(1.0, base, (0.90, 0.90, 0.95, 1.0), "MULTIPLY"))
    down = N.smooth(0.05, -0.8, nrm[2])
    base = N.mix(N.math("MULTIPLY", hard, down), base, N.mix(1.0, base, (0.80, 0.76, 0.82, 1.0), "MULTIPLY"))
    # Creases inked dark brown.
    crease = N.smooth(0.80, 0.46, ao_node(look.get("ink_width", 0.007), False))
    if look.get("ink_skip"):
        # nor ink and chips
        a, b = look["ink_skip"]
        ax = N.math("ABSOLUTE", pos_x)
        out = N.math("MAXIMUM", N.math("LESS_THAN", ax, a), N.math("GREATER_THAN", ax, b))
        out = N.math("MAXIMUM", out, N.math("LESS_THAN", pos_z, 1.2))
        crease = N.math("MULTIPLY", crease, N.math("ADD", 0.2, N.math("MULTIPLY", out, 0.8)))
        worn = N.math("MULTIPLY", worn, N.math("ADD", 0.3, N.math("MULTIPLY", out, 0.7)))
    base = N.mix(N.math("MULTIPLY", crease, look.get("ink", 0.8)), base,
                 N.mix(1.0, base, (0.16, 0.105, 0.085, 1.0), "MULTIPLY"))
    # Edges: the paint's light lip, broken where it has chipped to an ochre undercoat.
    lip = N.math("MULTIPLY", convex(0.0025), worn)
    base = N.mix(N.math("MULTIPLY", lip, N.math("MULTIPLY", hard, 0.5)), base,
                 N.mix(1.0, base, (0.22, 0.2, 0.17, 1.0), "ADD"))
    breakup = noise(34.0, 5.0, 0.7)
    near = convex(0.0055)
    chips = N.math("MULTIPLY", N.smooth(0.555, 0.585, N.math("ADD", breakup, N.math("MULTIPLY", near, 0.10))),
                   N.math("MULTIPLY", N.smooth(0.05, 0.4, near), N.math("MULTIPLY", hard, worn)))
    spots = N.math("MULTIPLY", N.smooth(0.735, 0.75, breakup), N.math("MULTIPLY", hard, worn))
    chips = N.math("MAXIMUM", chips, spots)
    core = N.smooth(0.46, 0.60, noise(70.0, 2.0, 0.5))
    base = N.mix(chips, base, N.mix(core, (0.42, 0.215, 0.08, 1.0), (0.13, 0.075, 0.05, 1.0)))
    # Scratches: thin broken lines in two directions.
    sc = N.math("MAXIMUM", N.smooth(0.715, 0.735, stretched((9.0, 210.0, 26.0))),
                N.smooth(0.72, 0.74, stretched((170.0, 30.0, 11.0))))
    sc = N.math("MULTIPLY", sc, N.math("MULTIPLY", hard, worn))
    base = N.mix(N.math("MULTIPLY", sc, 0.5), base, N.mix(1.0, base, (0.55, 0.45, 0.36, 1.0), "MULTIPLY"))
    # Runs of dirt down the body and the legs (the arms lie flat in the rest pose).
    runs = N.math("MULTIPLY", N.smooth(0.56, 0.74, stretched((75.0, 75.0, 3.2), 3.0)),
                  N.smooth(0.24, 0.20, N.math("ABSOLUTE", pos_x)))
    runs = N.math("MULTIPLY", runs, N.math("MULTIPLY", hard, N.math("MULTIPLY", worn, 0.42)))
    base = N.mix(runs, base, N.mix(1.0, base, (0.60, 0.43, 0.28, 1.0), "MULTIPLY"))
    # Webbing ribs and leather grain.
    x, y, z = pos
    k = 2 * math.pi / 0.0026
    rib = N.math("SINE", N.math("MULTIPLY", N.math("ADD", N.math("ADD", x, N.math("MULTIPLY", y, 0.9)), z), k))
    rib2 = N.math("SINE", N.math("MULTIPLY", N.math("SUBTRACT", N.math("ADD", x, N.math("MULTIPLY", y, 0.9)), z), k))
    ribs = N.math("MULTIPLY", N.math("MULTIPLY", rib, rib2), web)
    base = N.mulc(base, N.math("ADD", 1.0, N.math("MULTIPLY", ribs, 0.16)))
    grain = noise(230.0, 3.0, 0.6)
    base = N.mulc(base, N.math("ADD", 1.0, N.math("MULTIPLY", leather, N.math("MULTIPLY",
                                                                              N.math("SUBTRACT", grain, 0.5), 1.1))))
    # The relief.
    fine = N.math("MULTIPLY", N.math("SUBTRACT", noise(120.0, 3.0, 0.6), 0.5), 0.00016)
    h = N.math("ADD", height, N.math("MULTIPLY", hard, fine))
    h = N.math("SUBTRACT", h, N.math("MULTIPLY", chips, 0.00022))
    h = N.math("SUBTRACT", h, N.math("MULTIPLY", sc, 0.00012))
    h = N.math("ADD", h, N.math("MULTIPLY", ribs, 0.00022))
    h = N.math("ADD", h, N.math("MULTIPLY", leather, N.math("MULTIPLY", grain, 0.0005)))
    r = N.math("ADD", rough, N.math("MULTIPLY", chips, 0.25))
    r = N.math("ADD", r, N.math("MULTIPLY", N.math("SUBTRACT", drift, 0.5), N.math("MULTIPLY", hard, 0.28)))
    r = N.math("ADD", r, N.math("MULTIPLY", crease, 0.2))
    return base, h, r

def cycles_output(nt):
    outs = [n for n in nt.nodes if n.type == "OUTPUT_MATERIAL"]
    return outs[0]


def use_device(scene):
    """Cycles on the CPU, or on the graphics card with VALETF_ROBOT_GPU=1 (then run it in a GPU slot)."""
    import os
    scene.cycles.device = "CPU"
    if os.environ.get("VALETF_ROBOT_GPU"):
        prefs = bpy.context.preferences.addons["cycles"].preferences
        prefs.compute_device_type = "OPTIX"
        prefs.refresh_devices()
        for d in prefs.devices:
            d.use = d.type == "OPTIX"
        scene.cycles.device = "GPU"


def bake_maps(ob, tag, size, work, look, samples=24, emit_size=1024):
    """Bakes the painted finish of `ob` (UV 'atlas', the paint attributes) into base colour, ORM and emissive
    maps under `work`; returns their paths."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    use_device(scene)
    scene.render.bake.use_selected_to_active = False
    if scene.world is None:
        scene.world = bpy.data.worlds.new("World")
    scene.world.light_settings.distance = look.get("ao_distance", 0.07)
    work.mkdir(parents=True, exist_ok=True)
    mat = bpy.data.materials.new(f"_bake_{tag}")
    mat.use_nodes = True
    nt = mat.node_tree
    for n in list(nt.nodes):
        if n.type != "OUTPUT_MATERIAL":
            nt.nodes.remove(n)
    out = cycles_output(nt)
    ob.data.materials.clear()
    ob.data.materials.append(mat)

    def image(name, sz, cs):
        im = bpy.data.images.get(name)
        if im:
            bpy.data.images.remove(im)
        im = bpy.data.images.new(name, sz, sz, alpha=False, float_buffer=False)
        im.colorspace_settings.name = cs
        return im

    def bake_into(img, kind, socket=None, smp=4, height=None):
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = img
        nt.nodes.active = tex
        em = None
        if socket is not None:
            em = nt.nodes.new("ShaderNodeEmission")
            nt.links.new(socket, em.inputs["Color"])
            nt.links.new(em.outputs[0], out.inputs["Surface"])
        else:
            dif = nt.nodes.new("ShaderNodeBsdfDiffuse")
            nt.links.new(dif.outputs[0], out.inputs["Surface"])
            em = dif
            if height is not None:
                bump = nt.nodes.new("ShaderNodeBump")
                bump.inputs["Strength"].default_value = 1.0
                bump.inputs["Distance"].default_value = 1.0
                nt.links.new(height, bump.inputs["Height"])
                nt.links.new(bump.outputs[0], dif.inputs["Normal"])
        scene.cycles.samples = smp
        activate([ob])
        t = time.time()
        bpy.ops.object.bake(type=kind, use_clear=True, margin=8, margin_type="EXTEND", target="IMAGE_TEXTURES")
        log(f"baked {img.name} ({kind}) in {time.time() - t:.0f}s")
        nt.nodes.remove(tex)
        nt.nodes.remove(em)

    ao_img = image(f"_{tag}_ao", size, "Non-Color")
    # Only this mesh takes part in the occlusion: the distant mesh and the arms lie in the same place, and where a
    # curved shell's decimated copy stands a hair outside it, it would bake grey patches into the shell.
    others = [o for o in scene.objects if o.type == "MESH" and o is not ob and not o.hide_render]
    for o in others:
        o.hide_render = True
    bake_into(ao_img, "AO", None, smp=samples)
    base_s, orm_s, emit_s = paint_nodes(mat, ao_img, look)
    paths = {}
    base = image(f"{tag}_basecolor", size, "sRGB")
    bake_into(base, "EMIT", base_s, smp=8)
    orm = image(f"{tag}_orm", size // 2 if look.get("sheets") else size, "Non-Color")
    bake_into(orm, "EMIT", orm_s, smp=8)
    emit = image(f"{tag}_emissive", emit_size, "sRGB")
    bake_into(emit, "EMIT", emit_s, smp=2)
    maps = [("base", base, "JPEG"), ("orm", orm, "JPEG"), ("emit", emit, "JPEG")]
    if look.get("_height") is not None:
        nor = image(f"{tag}_normal", size, "Non-Color")
        bake_into(nor, "NORMAL", None, smp=8, height=look.pop("_height"))
        maps.append(("normal", nor, "JPEG"))
    for o in others:
        o.hide_render = False
    for key, im, fmt in maps:
        p = work / f"{im.name}.jpg"
        im.filepath_raw = str(p)
        im.file_format = fmt
        im.save(filepath=str(p), quality=92)
        paths[key] = p
    ob.data.materials.clear()
    bpy.data.materials.remove(mat)
    return paths


def game_material(name, paths, emit_strength):
    """The exported material: base colour, ORM (occlusion R, roughness G, metallic B) and emissive maps."""
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    mat.use_backface_culling = True
    nt = mat.node_tree
    P = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")

    def tex(path, cs, loc):
        n = nt.nodes.new("ShaderNodeTexImage")
        n.image = bpy.data.images.load(str(path), check_existing=True)
        n.image.colorspace_settings.name = cs
        n.location = loc
        return n

    tb = tex(paths["base"], "sRGB", (-700, 300))
    nt.links.new(tb.outputs["Color"], P.inputs["Base Color"])
    to = tex(paths["orm"], "Non-Color", (-700, 0))
    sep = nt.nodes.new("ShaderNodeSeparateColor")
    sep.location = (-400, 0)
    nt.links.new(to.outputs["Color"], sep.inputs[0])
    nt.links.new(sep.outputs[1], P.inputs["Roughness"])
    nt.links.new(sep.outputs[2], P.inputs["Metallic"])
    if "normal" in paths:
        tn = tex(paths["normal"], "Non-Color", (-700, -600))
        nm = nt.nodes.new("ShaderNodeNormalMap")
        nm.uv_map = "atlas"
        nm.location = (-400, -600)
        nt.links.new(tn.outputs["Color"], nm.inputs["Color"])
        nt.links.new(nm.outputs[0], P.inputs["Normal"])
    te = tex(paths["emit"], "sRGB", (-700, -300))
    nt.links.new(te.outputs["Color"], P.inputs["Emission Color"])
    P.inputs["Emission Strength"].default_value = emit_strength
    g = bpy.data.node_groups.get("glTF Material Output") or bpy.data.node_groups.new("glTF Material Output",
                                                                                       "ShaderNodeTree")
    if not g.interface.items_tree:
        g.interface.new_socket("Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
        g.interface.new_socket("Thickness", in_out="INPUT", socket_type="NodeSocketFloat")
    gn = nt.nodes.new("ShaderNodeGroup")
    gn.node_tree = g
    gn.location = (-100, -500)
    nt.links.new(sep.outputs[0], gn.inputs["Occlusion"])
    return mat


def flat_material(name, emit_strength):
    """The quick-look material: the zone colours straight from the attributes (no bake)."""
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    P = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    N = Nodes(nt)
    paint = N.node("ShaderNodeVertexColor", layer_name="paint").outputs["Color"]
    props = N.node("ShaderNodeVertexColor", layer_name="props").outputs["Color"]
    emit = N.node("ShaderNodeVertexColor", layer_name="emit").outputs["Color"]
    r, m, _ = N.sep(props)
    N.link(paint, P.inputs["Base Color"])
    N.link(r, P.inputs["Roughness"])
    N.link(m, P.inputs["Metallic"])
    N.link(emit, P.inputs["Emission Color"])
    P.inputs["Emission Strength"].default_value = emit_strength
    return mat


def strip_attributes(ob):
    me = ob.data
    for nm in [a.name for a in me.color_attributes]:
        me.color_attributes.remove(me.color_attributes[nm])
    for nm in ("zone", "crest", "lod0_only", "tone"):
        a = me.attributes.get(nm)
        if a:
            me.attributes.remove(a)


# ================================================================================================ sockets
def socket(rig, name, bone, matrix):
    e = bpy.data.objects.get(name) or bpy.data.objects.new(name, None)
    if e.name not in bpy.context.scene.collection.objects and not e.users_collection:
        bpy.context.scene.collection.objects.link(e)
    e.empty_display_type = "ARROWS"
    e.empty_display_size = 0.06
    e.parent = rig
    e.parent_type = "BONE"
    e.parent_bone = bone
    bpy.context.view_layer.update()
    e.matrix_world = matrix
    bpy.context.view_layer.update()
    return e


# ================================================================================================ export
def export_glb(path, objs, rig, animations=True, tangents=False):
    for o in bpy.context.view_layer.objects:
        o.select_set(o in objs)
    bpy.context.view_layer.objects.active = rig
    path.parent.mkdir(parents=True, exist_ok=True)
    props = {p.identifier for p in bpy.ops.export_scene.gltf.get_rna_type().properties}
    want = dict(
        filepath=str(path), export_format="GLB", use_selection=True, export_yup=True, export_apply=False,
        export_texcoords=True, export_normals=True, export_tangents=tangents, export_materials="EXPORT",
        export_image_format="AUTO", export_jpeg_quality=92, export_skins=True, export_all_influences=False,
        export_def_bones=False, export_animations=animations, export_animation_mode="ACTIONS",
        export_force_sampling=True, export_frame_step=1, export_anim_single_armature=True,
        export_reset_pose_bones=True, export_optimize_animation_size=True, export_morph=False,
        export_extras=False, export_cameras=False, export_lights=False, export_bake_animation=False,
        export_anim_slide_to_zero=True, export_vertex_color="NONE",
    )
    bpy.ops.export_scene.gltf(**{k: v for k, v in want.items() if k in props})
    log("exported", path, f"{path.stat().st_size / 1e6:.2f} MB")


# ================================================================================================ renders
def pose_clip(rig, clip, t):
    """Poses the rig at share `t` of one of Rain's clips."""
    act = bpy.data.actions[clip]
    ad = rig.animation_data
    ad.action = act
    try:
        if act.slots:
            ad.action_slot = act.slots[0]
    except Exception:
        pass
    f0, f1 = act.frame_range
    bpy.context.scene.frame_set(int(round(f0 + (f1 - f0) * t)))
    bpy.context.view_layer.update()


def rest_pose(rig):
    if rig.animation_data:
        rig.animation_data.action = None
    for pb in rig.pose.bones:
        pb.rotation_quaternion = (1, 0, 0, 0)
        pb.location = (0, 0, 0)
    bpy.context.view_layer.update()


def a_pose(rig, deg=52.0, elbow=14.0, legs=3.5):
    """Arms down and legs a little apart like the concept sheets (the T-pose is only the rest pose)."""
    rest_pose(rig)
    for s, sign in (("l", 1.0), ("r", -1.0)):
        for b, ang, axis in ((f"upperarm_{s}", deg * sign, "Y"), (f"lowerarm_{s}", -elbow * sign, "Z"),
                             (f"thigh_{s}", -legs * sign, "Y"), (f"foot_{s}", legs * sign, "Y")):
            pb = rig.pose.bones[b]
            head = pb.head.copy()
            r = Matrix.Translation(head) @ Matrix.Rotation(math.radians(ang), 4, axis) @ Matrix.Translation(-head)
            pb.matrix = r @ pb.matrix
            bpy.context.view_layer.update()


def studio(bg=(0.62, 0.63, 0.66), exposure=-0.35):
    """A soft three-point studio on a light grey ground, like the concept sheets."""
    scene = bpy.context.scene
    world = bpy.data.worlds.get("RobotStudio") or bpy.data.worlds.new("RobotStudio")
    world.use_nodes = True
    bgn = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
    bgn.inputs[0].default_value = (*bg, 1)
    bgn.inputs[1].default_value = 0.6
    scene.world = world
    world.light_settings.distance = 0.2
    for nm, loc, energy, size, color in [
        ("L_Key", (-2.6, -3.4, 3.6), 420, 2.5, (1.0, 0.97, 0.93)),
        ("L_Fill", (3.4, -2.8, 2.0), 160, 3.5, (0.88, 0.92, 1.0)),
        ("L_Rim", (1.6, 3.8, 3.2), 420, 2.0, (0.85, 0.93, 1.0)),
        ("L_RimL", (-2.4, 3.4, 2.0), 250, 2.0, (1.0, 0.92, 0.86)),
    ]:
        if bpy.data.objects.get(nm):
            continue
        ld = bpy.data.lights.new(nm, "AREA")
        ld.energy = energy
        ld.size = size
        ld.color = color
        lo = bpy.data.objects.new(nm, ld)
        lo.location = loc
        lo.rotation_euler = (Vector((0, 0, 0.95)) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
        scene.collection.objects.link(lo)
    if not bpy.data.objects.get("_Floor"):
        me = bpy.data.meshes.new("_Floor")
        bm = bmesh.new()
        bmesh.ops.create_grid(bm, x_segments=1, y_segments=1, size=12)
        bm.to_mesh(me)
        bm.free()
        fl = bpy.data.objects.new("_Floor", me)
        scene.collection.objects.link(fl)
        m = bpy.data.materials.new("_FloorMat")
        m.use_nodes = True
        P = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        P.inputs["Base Color"].default_value = (*bg, 1)
        P.inputs["Roughness"].default_value = 0.9
        fl.data.materials.append(m)
        try:
            fl.is_shadow_catcher = True
        except Exception:
            pass
    try:
        scene.view_settings.view_transform = "AgX"
        scene.view_settings.look = "AgX - Medium High Contrast"
    except Exception:
        pass
    scene.view_settings.exposure = exposure
    scene.render.engine = "CYCLES"
    use_device(scene)
    scene.cycles.use_denoising = True
    try:
        scene.cycles.denoiser = "OPENIMAGEDENOISE"
    except Exception:
        pass


def camera(name="_Cam", lens=60):
    cd = bpy.data.cameras.get(name) or bpy.data.cameras.new(name)
    cam = bpy.data.objects.get(name) or bpy.data.objects.new(name, cd)
    if not cam.users_collection:
        bpy.context.scene.collection.objects.link(cam)
    cd.lens = lens
    cd.clip_start = 0.05
    cd.clip_end = 100
    bpy.context.scene.camera = cam
    return cam


def shoot(path, direction, center, height, res=(900, 1200), lens=60, samples=48, margin=1.10):
    """Renders one view: the camera along `direction` from `center`, framing `height` metres tall."""
    scene = bpy.context.scene
    scene.render.resolution_x, scene.render.resolution_y = res
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.cycles.samples = samples
    cam = camera(lens=lens)
    d = Vector(direction).normalized()
    sensor = cam.data.sensor_width
    aspect = res[1] / res[0]
    fov_v = 2 * math.atan(sensor / (2 * lens)) if aspect >= 1 else 2 * math.atan(sensor * aspect / (2 * lens))
    dist = (height * margin / 2) / math.tan(fov_v / 2)
    cam.location = Vector(center) + d * dist
    cam.rotation_euler = (Vector(center) - cam.location).to_track_quat("-Z", "Y").to_euler()
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    px = load_pixels(path)
    a = px[..., 3:4]
    px[..., :3] = px[..., :3] * a + np.array(BG_SRGB, dtype=np.float32) * (1.0 - a)
    px[..., 3] = 1.0
    save_png(px, path)
    log("rendered", Path(path).name)
    return path


BG_SRGB = (0.83, 0.835, 0.85)


def shoot_at(path, eye, target, res=(1600, 900), fov_deg=68.0, samples=48):
    """Renders from `eye` looking at `target` with a vertical field of view of `fov_deg` (the game's view)."""
    scene = bpy.context.scene
    scene.render.resolution_x, scene.render.resolution_y = res
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.cycles.samples = samples
    cam = camera()
    cam.data.sensor_fit = "VERTICAL"
    cam.data.angle_y = math.radians(fov_deg)
    cam.location = Vector(eye)
    cam.rotation_euler = (Vector(target) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    cam.data.sensor_fit = "AUTO"
    px = load_pixels(path)
    a = px[..., 3:4]
    px[..., :3] = px[..., :3] * a + np.array(BG_SRGB, dtype=np.float32) * (1.0 - a)
    px[..., 3] = 1.0
    save_png(px, path)
    log("rendered", Path(path).name)
    return path


def save_png(px, path):
    h, w = px.shape[:2]
    img = bpy.data.images.new("_png", w, h, alpha=True)
    img.pixels.foreach_set(px.astype(np.float32).ravel())
    img.file_format = "PNG"
    img.filepath_raw = str(path)
    img.save()
    bpy.data.images.remove(img)
    return path


def load_pixels(path):
    im = bpy.data.images.load(str(path), check_existing=False)
    w, h = im.size
    px = np.empty(w * h * 4, dtype=np.float32)
    im.pixels.foreach_get(px)
    bpy.data.images.remove(im)
    return px.reshape(h, w, 4)


def save_jpeg(px, path, quality=90):
    h, w = px.shape[:2]
    img = bpy.data.images.new("_jpeg", w, h, alpha=False)
    img.pixels.foreach_set(px.astype(np.float32).ravel())
    img.file_format = "JPEG"
    img.filepath_raw = str(path)
    img.save(filepath=str(path), quality=quality)
    bpy.data.images.remove(img)
    return path


def sheet(paths, out, cols, bg=(0.13, 0.135, 0.15)):
    """Side by side (same-size images), saved as JPEG."""
    ims = [load_pixels(p) for p in paths]
    h, w = ims[0].shape[:2]
    rows = math.ceil(len(ims) / cols)
    buf = np.ones((h * rows, w * cols, 4), dtype=np.float32)
    buf[..., :3] = bg
    for i, px in enumerate(ims):
        r, c = divmod(i, cols)
        y0 = (rows - 1 - r) * h
        buf[y0:y0 + h, c * w:(c + 1) * w] = px[:h, :w]
    return save_jpeg(buf, out)


def fit_width(px, w):
    """Nearest-neighbour resample to width `w` (for the comparison sheets)."""
    h0, w0 = px.shape[:2]
    h = int(round(h0 * w / w0))
    ys = (np.arange(h) * h0 / h).astype(int)
    xs = (np.arange(w) * w0 / w).astype(int)
    return px[ys][:, xs]


def compare(top_path, bottom_path, out):
    """A concept sheet above a render sheet, same width."""
    a = load_pixels(top_path)
    b = load_pixels(bottom_path)
    w = max(a.shape[1], b.shape[1])
    a, b = fit_width(a, w), fit_width(b, w)
    buf = np.concatenate([b, a], axis=0)  # Blender pixels run bottom-up: the first rows are the bottom
    return save_jpeg(buf, out)


def write_json(path, data):
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(data, indent=1) + "\n")


def args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    import argparse
    p = argparse.ArgumentParser()
    p.add_argument("frame", help="r6 or c3")
    p.add_argument("--quick", action="store_true", help="no bake: flat zone colours, small renders")
    p.add_argument("--tex", type=int, default=2048)
    p.add_argument("--samples", type=int, default=24, help="bake samples")
    p.add_argument("--no-render", action="store_true")
    p.add_argument("--no-export", action="store_true")
    p.add_argument("--draft", action="store_true", help="body bake only, saved as <id>_draft.blend in the work folder")
    p.add_argument("--views", default="turnaround", help="turnaround (the gun renders: render_hold.py)")
    return p.parse_args(argv)
