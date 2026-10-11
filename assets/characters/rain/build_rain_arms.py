"""Rain's arms for the first-person view: `game/assets/characters/rain/rain_arms.glb`.

    blender -b --factory-startup -P assets/characters/rain/build_rain_arms.py [-- --tex 2048 --samples 32]

Reads `rain.blend` (build_rain_anims.py). It keeps the faces of her close-up mesh that her arm bones move (all skin:
her top is sleeveless), on the same skeleton with the hand sockets, and dresses them for a camera inches away:
1. Fuller forearms and wrists (PROFILE): a radial scale about each forearm, largest at the wrist and none past the
   palm. It is weighted by each vertex's share on the arm bones, so the fingers and thumb keep their shape.
2. A knit cuff on each wrist (CUFF): charcoal cloth with a teal stripe, fitted to the skin by ray casts and skinned
   from the skin under it.
3. Their own UVs: her atlas islands for the arms, packed to fill the map, plus the cuffs'.
4. Their own maps (TEX):
   - base colour, from her atlas with a little tone (warmer knuckles and fingertips, paler palms, a touch darker
     toward the elbow) and ambient occlusion in the creases;
   - a tangent normal map, from a smoothed copy with fine skin grain and knit grain;
   - an ORM map (occlusion, roughness, metal).
5. Exported with that material and no clips: the game poses the arms with IK onto the gun.
It also saves `_work/rain_arms.blend`, the copy that render_fp_hands.py poses for its review renders.
"""
import argparse
import math
import sys
import time
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Vector, kdtree
from mathutils.bvhtree import BVHTree

sys.path.insert(0, str(Path(__file__).resolve().parent))
import rain_common as rc  # noqa: E402


def args():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    p = argparse.ArgumentParser()
    p.add_argument("--tex", type=int, default=2048, help="the maps' size")
    p.add_argument("--samples", type=int, default=32, help="AO bake samples")
    return p.parse_args(argv)


A = args()
T0 = time.time()


def log(*a):
    print(f"[arms {time.time() - T0:6.1f}s]", *a, flush=True)


ARM = ("upperarm", "lowerarm", "hand_", "index_", "middle_", "ring_", "pinky_", "thumb_")
MIN_WEIGHT = 0.6  # a face stays when every corner is at least this much on arm bones
OWN = ("upperarm", "lowerarm", "hand_")  # the arm's own bones (not the fingers): the fuller forearm follows them
# The radial scale about the forearm at t along it (0 the elbow joint, 1 the wrist joint): her forearms are slim
# for a first-person view that sees them from inches away, most of all at the wrist.
PROFILE = ((-0.30, 1.00), (0.00, 1.03), (0.30, 1.08), (0.50, 1.13), (0.70, 1.20), (0.85, 1.25), (0.95, 1.22),
           (1.05, 1.08), (1.15, 1.00))
# The cuff: from t0 to t1 along the forearm, its segments round, how far it stands off the skin, its stripe (share
# of its length) and colours (STYLE_GUIDE: charcoal-cloth, teal).
CUFF = dict(t=(0.66, 0.86), segments=32, gap=0.0009, lift=0.0016, sink=0.002, stripe=(0.68, 0.78),
            cloth=(0.035, 0.037, 0.045), accent=(0.0, 0.70, 0.62), rough=0.85)

# ------------------------------------------------------------------------------------------------ 1. the arm faces

bpy.ops.wm.open_mainfile(filepath=str(rc.HERE / "rain.blend"))
scene = bpy.context.scene
rig = bpy.data.objects["RAIN_Rig"]
lod0 = bpy.data.objects["RAIN_LOD0"]
if rig.animation_data:
    rig.animation_data.action = None
    for t in rig.animation_data.nla_tracks:
        t.mute = True
for pb in rig.pose.bones:
    pb.rotation_quaternion = (1, 0, 0, 0)
    pb.location = (0, 0, 0)

arms = lod0.copy()
arms.data = lod0.data.copy()
arms.name = arms.data.name = "RAIN_Arms"
lod0.users_collection[0].objects.link(arms)
for o in scene.objects:  # only the arms render (and shade each other) in the bakes
    if o.type == "MESH" and o is not arms:
        o.hide_render = True
arms.hide_set(False)
arms.hide_viewport = arms.hide_render = False
if arms.data.shape_keys:
    arms.shape_key_clear()
names = [g.name for g in arms.vertex_groups]
keep_v = []
for v in arms.data.vertices:
    keep_v.append(sum(g.weight for g in v.groups if names[g.group].startswith(ARM)) >= MIN_WEIGHT)
bm = bmesh.new()
bm.from_mesh(arms.data)
bm.verts.ensure_lookup_table()
bmesh.ops.delete(bm, geom=[f for f in bm.faces if not all(keep_v[v.index] for v in f.verts)], context="FACES")
bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
bm.to_mesh(arms.data)
bm.free()
log(f"{len(arms.data.polygons)} skin triangles")

# ------------------------------------------------------------------------------------------------ 2. fuller forearms

to_mesh = arms.matrix_world.inverted() @ rig.matrix_world


def forearm(side):
    """The forearm's axis in the mesh's space: its start (the elbow joint), direction and length."""
    a = to_mesh @ rig.data.bones[f"lowerarm_{side}"].head_local
    b = to_mesh @ rig.data.bones[f"hand_{side}"].head_local
    return a, (b - a).normalized(), (b - a).length


AX = {s: forearm(s) for s in ("r", "l")}


def side_of(co):
    return "r" if co.x < 0 else "l"  # her right is -X


def along(co):
    a, d, n = AX[side_of(co)]
    return (co - a).dot(d) / n


def radial(co):
    a, d, _ = AX[side_of(co)]
    q = co - a
    return q - d * q.dot(d)


def wrist_radii(label):
    for t in (0.5, 0.88):
        rs = sorted(radial(v.co).length for v in arms.data.vertices if side_of(v.co) == "r" and abs(along(v.co) - t) < 0.03)
        if rs:
            log(f"{label}: forearm radius at t={t}: median {rs[len(rs) // 2] * 1000:.1f} mm, max {rs[-1] * 1000:.1f} mm")


wrist_radii("before")
pt, pf = zip(*PROFILE)
for v in arms.data.vertices:
    f = float(np.interp(along(v.co), pt, pf))
    if f == 1.0:
        continue
    total = sum(g.weight for g in v.groups) or 1.0
    own = sum(g.weight for g in v.groups if names[g.group].startswith(OWN)) / total
    r = radial(v.co)
    v.co = v.co - r + r * (1.0 + (f - 1.0) * own)
arms.data.update()
wrist_radii("after")

# ------------------------------------------------------------------------------------------------ 3. the cuffs

ATLAS = arms.data.uv_layers.active.name
arms.data.uv_layers.new(name="UV_Arms")  # a copy of the atlas UVs, packed below
cuff_mat = bpy.data.materials.new("M_Cuff")
arms.data.materials.append(cuff_mat)
CUFF_SLOT = len(arms.data.materials) - 1

bm = bmesh.new()
bm.from_mesh(arms.data)
bm.verts.ensure_lookup_table()
bm.faces.ensure_lookup_table()
uv_new = bm.loops.layers.uv["UV_Arms"]
deform = bm.verts.layers.deform.verify()
skin_verts = list(bm.verts)
bvh = BVHTree.FromBMesh(bm)
kd = kdtree.KDTree(len(skin_verts))
for i, v in enumerate(skin_verts):
    kd.insert(v.co, i)
kd.balance()


def uv_density():
    """Her atlas's texels per metre on the arms (the cuffs get the same)."""
    a3 = auv = 0.0
    for f in bm.faces:
        a3 += f.calc_area()
        p = [lp[uv_new].uv for lp in f.loops]
        auv += abs(sum(p[i].x * p[i - 1].y - p[i - 1].x * p[i].y for i in range(len(p)))) / 2
    return math.sqrt(auv / max(a3, 1e-9))


DENSITY = uv_density()


def cuff(side, u_offset):
    a, d, n = AX[side]
    ref = Vector((0.0, 0.0, 1.0))
    u = (ref - d * ref.dot(d)).normalized()
    w = d.cross(u)
    t0, t1 = CUFF["t"]
    seg = CUFF["segments"]
    # Each end is a wall from under the skin to the cuff's edge at one place along the arm, so the cuff meets the skin
    # in a clean ring; between them the cuff stands a little proud of the skin.
    edge, top = CUFF["gap"], CUFF["gap"] + CUFF["lift"]
    rings = [(t0, -CUFF["sink"]), (t0, edge), (t0 + 0.05, top), ((t0 + t1) / 2, top), (t1 - 0.05, top), (t1, edge),
             (t1, -CUFF["sink"])]
    grid = []
    for t, dr in rings:
        c = a + d * (t * n)
        radii = []
        for k in range(seg):
            ang = 2 * math.pi * k / seg
            out = u * math.cos(ang) + w * math.sin(ang)
            hit = bvh.ray_cast(c, out, 0.08)
            radii.append(hit[3] if hit[0] is not None else None)
        known = [r for r in radii if r is not None] or [0.03]
        radii = [r if r is not None else max(known) for r in radii]
        # a cuff is a smooth tube: round the skin's bumps up, never down
        smooth = [max(radii[k], (radii[k - 1] + radii[k] + radii[(k + 1) % seg]) / 3) for k in range(seg)]
        ring = []
        for k in range(seg):
            ang = 2 * math.pi * k / seg
            ring.append(bm.verts.new(c + (u * math.cos(ang) + w * math.sin(ang)) * (smooth[k] + dr)))
        grid.append(ring)
    circ = 2 * math.pi * 0.026
    # v by the profile's length (the walls included), so no face has a flat UV
    vs = [0.0]
    for i in range(1, len(grid)):
        vs.append(vs[-1] + (grid[i][0].co - grid[i - 1][0].co).length)
    for i in range(len(grid) - 1):
        for k in range(seg):
            k1 = (k + 1) % seg
            f = bm.faces.new((grid[i][k], grid[i][k1], grid[i + 1][k1], grid[i + 1][k]))
            f.material_index = CUFF_SLOT
            f.smooth = True
            for lp, (ii, kk) in zip(f.loops, ((i, k), (i, k + 1), (i + 1, k + 1), (i + 1, k))):
                lp[uv_new].uv = (u_offset + kk / seg * circ * DENSITY, vs[ii] * DENSITY - 5.0)
    # its weights: the skin's under it (the nearest four skin vertices, by inverse distance)
    for ring in grid:
        for v in ring:
            acc = {}
            near = kd.find_n(v.co, 4)
            for co, idx, dist in near:
                wgt = 1.0 / max(dist, 1e-4)
                for g, x in skin_verts[idx][deform].items():
                    acc[g] = acc.get(g, 0.0) + x * wgt
            top = sorted(acc.items(), key=lambda kv: -kv[1])[:4]
            s = sum(x for _, x in top) or 1.0
            for g, x in top:
                v[deform][g] = x / s
    return seg * (len(grid) - 1)


quads = cuff("r", 3.0) + cuff("l", 4.0)
bm.normal_update()
bm.to_mesh(arms.data)
bm.free()
log(f"cuffs: {quads} quads")

# ------------------------------------------------------------------------------------------------ 4. own UVs

uvs = arms.data.uv_layers
uvs.active = uvs["UV_Arms"]
for o in bpy.context.view_layer.objects:
    o.select_set(o == arms)
bpy.context.view_layer.objects.active = arms
bpy.ops.object.mode_set(mode="EDIT")
bpy.ops.mesh.reveal()
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.select_all(action="SELECT")
try:
    bpy.ops.uv.pack_islands(rotate=True, margin=0.004, shape_method="CONCAVE", margin_method="SCALED")
except TypeError:
    bpy.ops.uv.pack_islands(rotate=True, margin=0.004)
bpy.ops.object.mode_set(mode="OBJECT")
arr = np.empty(len(uvs["UV_Arms"].uv) * 2, dtype=np.float32)
uvs["UV_Arms"].uv.foreach_get("vector", arr)
arr = arr.reshape(-1, 2)
log(f"UV_Arms: u {arr[:, 0].min():.3f}..{arr[:, 0].max():.3f} v {arr[:, 1].min():.3f}..{arr[:, 1].max():.3f}")

# ------------------------------------------------------------------------------------------------ 5. the maps

TEX = A.tex
skin_mat = arms.data.materials[0]
nt = skin_mat.node_tree
uvn = nt.nodes.new("ShaderNodeUVMap")
uvn.uv_map = ATLAS
for n in nt.nodes:
    if n.type == "TEX_IMAGE":
        nt.links.new(uvn.outputs["UV"], n.inputs["Vector"])
    if n.type == "NORMAL_MAP":
        n.uv_map = ATLAS
SKIN_BSDF = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")

# The cuff: knit cloth with a stripe, by its UVs' v (0 at t0, along its length).
cuff_mat.use_nodes = True
cn = cuff_mat.node_tree
CUFF_BSDF = next(n for n in cn.nodes if n.type == "BSDF_PRINCIPLED")
cuv = cn.nodes.new("ShaderNodeUVMap")
cuv.uv_map = "UV_Arms"
# the stripe band, in the cuff's own length: a generated attribute would do as well, but its UV v is enough
CUFF_BSDF.inputs["Roughness"].default_value = CUFF["rough"]
CUFF_BSDF.inputs["Base Color"].default_value = (*CUFF["cloth"], 1.0)

# A vertex attribute for the stripe (share of the cuff's length) and one for the skin's tone.
me = arms.data
tone = me.color_attributes.new("tone", "FLOAT_COLOR", "POINT")
band = me.attributes.new("band", "FLOAT", "POINT")
cuff_verts = set()
for p in me.polygons:
    if p.material_index == CUFF_SLOT:
        cuff_verts.update(p.vertices)
pose_heads = {b.name: to_mesh @ b.head_local for b in rig.data.bones}
pose_tails = {b.name: to_mesh @ b.tail_local for b in rig.data.bones}
JOINTS = [pose_heads[f"{f}_0{i}_{s}"] for f in ("index", "middle", "ring", "pinky", "thumb") for i in (1, 2, 3)
          for s in ("r", "l")]
TIPS = [pose_tails[f"{f}_03_{s}"] for f in ("index", "middle", "ring", "pinky", "thumb") for s in ("r", "l")]


def palm_normal(side):
    s = bpy.data.objects["RAIN_SOCKET_HandR" if side == "r" else "RAIN_SOCKET_HandL"].matrix_world
    v = s.to_3x3() @ Vector((1, 0, 0) if side == "r" else (0, 0, 1))
    return (to_mesh.to_3x3() @ v).normalized()


PALM = {s: palm_normal(s) for s in ("r", "l")}
t0c, t1c = CUFF["t"]
for v in me.vertices:
    if v.index in cuff_verts:
        tone.data[v.index].color = (1, 1, 1, 1)
        band.data[v.index].value = (along(v.co) - t0c) / (t1c - t0c)
        continue
    c = Vector((1.0, 1.0, 1.0))
    t = along(v.co)
    # a touch darker and cooler toward the elbow
    k = min(max((0.9 - t) / 1.2, 0.0), 1.0)
    c *= 1.0 - 0.07 * k
    c.z *= 1.0 + 0.02 * k
    # warmer knuckles, finger joints and fingertips
    near = min(min((v.co - j).length for j in JOINTS), min((v.co - j).length for j in TIPS))
    blush = max(0.0, 1.0 - near / 0.013) * 0.55
    c = Vector((c.x * (1 + 0.07 * blush), c.y * (1 - 0.06 * blush), c.z * (1 - 0.08 * blush)))
    # paler palms and finger fronts
    if t > 0.95 and v.normal.dot(PALM[side_of(v.co)]) > 0.35:
        c = Vector((c.x * 1.05, c.y * 1.04, c.z * 1.03))
    tone.data[v.index].color = (c.x, c.y, c.z, 1.0)
    band.data[v.index].value = 0.0

stripe_lo, stripe_hi = CUFF["stripe"]
attr = cn.nodes.new("ShaderNodeAttribute")
attr.attribute_name = "band"
ramp = cn.nodes.new("ShaderNodeValToRGB")
ramp.color_ramp.interpolation = "CONSTANT"
els = ramp.color_ramp.elements
els[0].position, els[0].color = 0.0, (*CUFF["cloth"], 1.0)
els[1].position, els[1].color = stripe_lo, (*CUFF["accent"], 1.0)
e3 = els.new(stripe_hi)
e3.color = (*CUFF["cloth"], 1.0)
cn.links.new(attr.outputs["Fac"], ramp.inputs["Fac"])
cn.links.new(ramp.outputs["Color"], CUFF_BSDF.inputs["Base Color"])

scene.render.engine = "CYCLES"
scene.cycles.device = "CPU"
if scene.world is None:
    scene.world = bpy.data.worlds.new("World")
scene.world.light_settings.distance = 0.03


def new_image(name, cs):
    img = bpy.data.images.new(name, TEX, TEX, alpha=False, float_buffer=False)
    img.colorspace_settings.name = cs
    return img


def emit_source(nt_, bsdf, what):
    """The socket feeding `what` of a Principled BSDF (or a constant node)."""
    s = bsdf.inputs[what]
    if s.is_linked:
        return s.links[0].from_socket
    c = nt_.nodes.new("ShaderNodeRGB")
    v = s.default_value
    c.outputs[0].default_value = tuple(v) if hasattr(v, "__len__") else (v, v, v, 1.0)
    return c.outputs[0]


def bake(kind, img, what=None, samples=4, objects=(arms,), active=arms, others=None):
    """Bakes into `img` on UV_Arms: `what` ('Base Color', 'Roughness', 'tone', or 'cuff': 1 on the cuffs) as
    emission, else the pass. `others` maps material names to images that take their faces instead."""
    undo = []
    for m in me.materials:
        t = m.node_tree
        tex = t.nodes.new("ShaderNodeTexImage")
        tex.image = (others or {}).get(m.name, img)
        t.nodes.active = tex
        made = [tex]
        out = next(n for n in t.nodes if n.type == "OUTPUT_MATERIAL" and n.is_active_output)
        surf = out.inputs["Surface"]
        old = surf.links[0].from_socket if surf.is_linked else None
        if what:
            em = t.nodes.new("ShaderNodeEmission")
            made.append(em)
            if what == "tone":
                at = t.nodes.new("ShaderNodeAttribute")
                at.attribute_name = "tone"
                made.append(at)
                src = at.outputs["Color"]
            elif what == "cuff":
                c = t.nodes.new("ShaderNodeRGB")
                c.outputs[0].default_value = (1, 1, 1, 1) if m == cuff_mat else (0, 0, 0, 1)
                made.append(c)
                src = c.outputs[0]
            else:
                bsdf = next(n for n in t.nodes if n.type == "BSDF_PRINCIPLED")
                n_before = set(t.nodes)
                src = emit_source(t, bsdf, what)
                made += [n for n in t.nodes if n not in n_before]
            t.links.new(src, em.inputs["Color"])
            t.links.new(em.outputs[0], surf)
        undo.append((t, surf, old, made))
    scene.cycles.samples = samples
    for o in bpy.context.view_layer.objects:
        o.select_set(o in objects)
    bpy.context.view_layer.objects.active = active
    t_start = time.time()
    bpy.ops.object.bake(type=kind, use_clear=True, margin=8, margin_type="EXTEND", normal_space="TANGENT",
                        target="IMAGE_TEXTURES", uv_layer="UV_Arms",
                        use_selected_to_active=len(objects) > 1, cage_extrusion=0.004, max_ray_distance=0.008)
    log(f"baked {what or kind} in {time.time() - t_start:.0f}s")
    for t, surf, old, made in undo:
        if what:
            for lk in list(surf.links):
                t.links.remove(lk)
            if old is not None:
                t.links.new(old, surf)
        for n in made:
            t.nodes.remove(n)


def pixels(img):
    a = np.empty(TEX * TEX * 4, dtype=np.float32)
    img.pixels.foreach_get(a)
    return a.reshape(TEX, TEX, 4)


def save(img, path, fmt, quality=92):
    img.filepath_raw = str(path)
    img.file_format = fmt
    if fmt == "JPEG":
        img.save(filepath=str(path), quality=quality)
    else:
        img.save()
    return path


rc.WORK.mkdir(parents=True, exist_ok=True)
base = new_image("arms_base_raw", "sRGB")
bake("EMIT", base, "Base Color")
tone_img = new_image("arms_tone", "Non-Color")
bake("EMIT", tone_img, "tone")
rough = new_image("arms_rough", "Non-Color")
bake("EMIT", rough, "Roughness")
ao = new_image("arms_ao", "Non-Color")
bake("AO", ao, samples=A.samples)

cuff_mask = new_image("arms_cuff_mask", "Non-Color")
bake("EMIT", cuff_mask, "cuff")

# The skin's normal map: from a smoothed copy of the skin (subdivided twice) with fine grain in its material.
high = arms.copy()
high.data = arms.data.copy()
high.name = "_ArmsHigh"
scene.collection.objects.link(high)
high.modifiers.clear()
high.parent = None
high.matrix_world = arms.matrix_world
hb = bmesh.new()
hb.from_mesh(high.data)
bmesh.ops.delete(hb, geom=[f for f in hb.faces if f.material_index == CUFF_SLOT], context="FACES")
bmesh.ops.delete(hb, geom=[v for v in hb.verts if not v.link_faces], context="VERTS")
hb.to_mesh(high.data)
hb.free()
sub = high.modifiers.new("smooth", "SUBSURF")
sub.levels = sub.render_levels = 2


def grain_material(name, scale, strength, knit):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    bsdf = next(n for n in t.nodes if n.type == "BSDF_PRINCIPLED")
    bump = t.nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value = strength
    bump.inputs["Distance"].default_value = 0.0004
    if knit:
        uvm = t.nodes.new("ShaderNodeUVMap")
        uvm.uv_map = "UV_Arms"
        wave = t.nodes.new("ShaderNodeTexWave")
        wave.wave_type = "BANDS"
        wave.bands_direction = "X"
        wave.inputs["Scale"].default_value = scale
        wave.inputs["Distortion"].default_value = 1.5
        t.links.new(uvm.outputs["UV"], wave.inputs["Vector"])
        t.links.new(wave.outputs["Fac"], bump.inputs["Height"])
    else:
        noise = t.nodes.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value = scale
        noise.inputs["Detail"].default_value = 6.0
        geo = t.nodes.new("ShaderNodeTexCoord")
        t.links.new(geo.outputs["Object"], noise.inputs["Vector"])
        t.links.new(noise.outputs["Fac"], bump.inputs["Height"])
    t.links.new(bump.outputs["Normal"], bsdf.inputs["Normal"])
    return m


high.data.materials.clear()
high.data.materials.append(grain_material("_SkinGrain", 900.0, 0.12, False))
spare = new_image("_spare", "Non-Color")
normal_skin = new_image("arms_normal_skin", "Non-Color")
bake("NORMAL", normal_skin, objects=(arms, high), active=arms, others={cuff_mat.name: spare})
bpy.data.objects.remove(high, do_unlink=True)
# The cuffs' own: their smooth shape with a knit grain, from themselves.
knit = grain_material("_Knit", 260.0, 0.35, True)
kb = next(n for n in knit.node_tree.nodes if n.type == "BUMP")
cn_bump = cn.nodes.new("ShaderNodeBump")
cn_bump.inputs["Strength"].default_value = kb.inputs["Strength"].default_value
cn_bump.inputs["Distance"].default_value = kb.inputs["Distance"].default_value
cn_wave = cn.nodes.new("ShaderNodeTexWave")
kw = next(n for n in knit.node_tree.nodes if n.type == "TEX_WAVE")
cn_wave.wave_type, cn_wave.bands_direction = kw.wave_type, kw.bands_direction
cn_wave.inputs["Scale"].default_value = kw.inputs["Scale"].default_value
cn_wave.inputs["Distortion"].default_value = kw.inputs["Distortion"].default_value
cn.links.new(cuv.outputs["UV"], cn_wave.inputs["Vector"])
cn.links.new(cn_wave.outputs["Fac"], cn_bump.inputs["Height"])
cn.links.new(cn_bump.outputs["Normal"], CUFF_BSDF.inputs["Normal"])
normal_cuff = new_image("arms_normal_cuff", "Non-Color")
bake("NORMAL", normal_cuff, others={skin_mat.name: spare})
normal = new_image("arms_normal", "Non-Color")
mask = pixels(cuff_mask)[..., :1] > 0.5
normal.pixels.foreach_set(np.where(mask, pixels(normal_cuff), pixels(normal_skin)).ravel())

# Combine: base x tone x a soft occlusion; ORM.
b = pixels(base)
tn = pixels(tone_img)
o = pixels(ao)[..., 0]
cuff_px = None
final = b.copy()
final[..., :3] = np.clip(b[..., :3] * tn[..., :3] * (0.78 + 0.22 * o)[..., None], 0.0, 1.0)
base_img = new_image("rain_arms_basecolor", "sRGB")
base_img.pixels.foreach_set(final.ravel())
paths = {"base": save(base_img, rc.WORK / "rain_arms_basecolor.jpg", "JPEG")}
orm = np.ones((TEX, TEX, 4), dtype=np.float32)
orm[..., 0] = 0.35 + 0.65 * o
orm[..., 1] = np.clip(pixels(rough)[..., 0], 0.3, 1.0)
orm[..., 2] = 0.0
orm_img = new_image("rain_arms_orm", "Non-Color")
orm_img.pixels.foreach_set(orm.ravel())
paths["orm"] = save(orm_img, rc.WORK / "rain_arms_orm.jpg", "JPEG")
paths["normal"] = save(normal, rc.WORK / "rain_arms_normal.png", "PNG")
log("maps:", {k: p.name for k, p in paths.items()})

# ------------------------------------------------------------------------------------------------ 6. the material

mat = bpy.data.materials.new("M_RainArms")
mat.use_nodes = True
mt = mat.node_tree
P = next(n for n in mt.nodes if n.type == "BSDF_PRINCIPLED")


def tex_node(path, cs, loc):
    n = mt.nodes.new("ShaderNodeTexImage")
    n.image = bpy.data.images.load(str(path), check_existing=False)
    n.image.colorspace_settings.name = cs
    n.location = loc
    return n


tb = tex_node(paths["base"], "sRGB", (-700, 300))
mt.links.new(tb.outputs["Color"], P.inputs["Base Color"])
to = tex_node(paths["orm"], "Non-Color", (-700, 0))
sep = mt.nodes.new("ShaderNodeSeparateColor")
mt.links.new(to.outputs["Color"], sep.inputs[0])
mt.links.new(sep.outputs[1], P.inputs["Roughness"])
mt.links.new(sep.outputs[2], P.inputs["Metallic"])
tnn = tex_node(paths["normal"], "Non-Color", (-700, -300))
nm = mt.nodes.new("ShaderNodeNormalMap")
nm.uv_map = "UV_Arms"
mt.links.new(tnn.outputs["Color"], nm.inputs["Color"])
mt.links.new(nm.outputs[0], P.inputs["Normal"])
g = bpy.data.node_groups.get("glTF Material Output") or bpy.data.node_groups.new("glTF Material Output",
                                                                                   "ShaderNodeTree")
if not g.interface.items_tree:
    g.interface.new_socket("Occlusion", in_out="INPUT", socket_type="NodeSocketFloat")
    g.interface.new_socket("Thickness", in_out="INPUT", socket_type="NodeSocketFloat")
gn = mt.nodes.new("ShaderNodeGroup")
gn.node_tree = g
mt.links.new(sep.outputs[0], gn.inputs["Occlusion"])

me.materials.clear()
me.materials.append(mat)
for p in me.polygons:
    p.material_index = 0
uvs.remove(uvs[ATLAS])
uvs["UV_Arms"].active = True
uvs["UV_Arms"].active_render = True
me.attributes.remove(me.attributes["band"])
me.color_attributes.remove(me.color_attributes["tone"])
bm = bmesh.new()
bm.from_mesh(me)
bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
bm.to_mesh(me)
bm.free()
log(f"{len(me.polygons)} triangles with the cuffs")

# ------------------------------------------------------------------------------------------------ 7. export

export = [rig, arms, bpy.data.objects["RAIN_SOCKET_HandR"], bpy.data.objects["RAIN_SOCKET_HandL"]]
for o in bpy.context.view_layer.objects:
    o.hide_set(False)
    o.select_set(o in export)
bpy.context.view_layer.objects.active = rig
out = rc.GAME_GLB.with_name("rain_arms.glb")
props = {p.identifier for p in bpy.ops.export_scene.gltf.get_rna_type().properties}
want = dict(
    filepath=str(out), export_format="GLB", use_selection=True, export_yup=True, export_apply=False,
    export_texcoords=True, export_normals=True, export_tangents=True, export_materials="EXPORT",
    export_image_format="AUTO", export_vertex_color="NONE", export_skins=True, export_all_influences=False,
    export_def_bones=False, export_animations=False, export_morph=False, export_extras=False, export_cameras=False,
    export_lights=False,
)
bpy.ops.export_scene.gltf(**{k: v for k, v in want.items() if k in props})
print(f"[arms] exported {out} {out.stat().st_size / 1e6:.2f} MB", flush=True)
# The review renders (render_fp_hands.py) pose this copy.
for o in [o for o in bpy.data.objects if o not in export]:
    bpy.data.objects.remove(o, do_unlink=True)
bpy.ops.file.pack_all()
bpy.ops.wm.save_as_mainfile(filepath=str(rc.WORK / "rain_arms.blend"), compress=True)
log("done")
