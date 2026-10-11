"""Blender: build the Wervik centre massing blockout from blockout.json and render player-height views.

blender -b --factory-startup -P blockout_render.py -- <blockout_dir> <out_dir> [view ...] [--samples N] [--save]
Views (local frame, metres, heading clockwise from north):
  square   Sint-Maartensplein, looking south-west at the town hall front
  church   Leiestraat by the Vrijdagmarkt, looking west at the church (the Panoramax 3faf9861 viewpoint)
  bridge   on the road bridge, looking north-north-west at the church and the river front (Panoramax 5e189363)
  aerial   oblique from above the river, south-east of the centre
"""
import json
import math
import os
import sys

import bmesh
import bpy
from mathutils import Vector
from mathutils.geometry import delaunay_2d_cdt

argv = sys.argv[sys.argv.index('--') + 1:]
SRC, OUT = argv[0], argv[1]
opts = argv[2:]
SAMPLES = int(opts[opts.index('--samples') + 1]) if '--samples' in opts else 64
VIEWS = [v for v in opts if not v.startswith('--') and not v.isdigit()] or ['square', 'church', 'bridge']
os.makedirs(OUT, exist_ok=True)
D = json.load(open(os.path.join(SRC, 'blockout.json')))
X0, X1, Y0, Y1 = D['region']

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene


def mat(name, rgb, rough=0.8, metal=0.0, tex=None):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    bsdf.inputs['Base Color'].default_value = (*rgb, 1.0)
    bsdf.inputs['Roughness'].default_value = rough
    bsdf.inputs['Metallic'].default_value = metal
    if tex:
        img = bpy.data.images.load(tex)
        tn = nt.nodes.new('ShaderNodeTexImage')
        tn.image = img
        nt.links.new(tn.outputs['Color'], bsdf.inputs['Base Color'])
    return m


def wall_mat(name, rgb, bay=2.2, storey=3.0, gap=0.42):
    """A flat wall colour with a grid of dark window openings (Brick Texture on metre UVs: u along, v up)."""
    m = mat(name, rgb)
    nt = m.node_tree
    bsdf = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    tc = nt.nodes.new('ShaderNodeTexCoord')
    br = nt.nodes.new('ShaderNodeTexBrick')
    br.offset = 0.0
    br.squash = 1.0
    br.inputs['Scale'].default_value = 1.0
    br.inputs['Brick Width'].default_value = bay
    br.inputs['Row Height'].default_value = storey
    br.inputs['Mortar Size'].default_value = gap
    br.inputs['Mortar Smooth'].default_value = 0.0
    br.inputs['Color1'].default_value = (0.025, 0.03, 0.035, 1)
    br.inputs['Color2'].default_value = (0.04, 0.045, 0.05, 1)
    br.inputs['Mortar'].default_value = (*rgb, 1)
    nt.links.new(tc.outputs['UV'], br.inputs['Vector'])
    nt.links.new(br.outputs['Color'], bsdf.inputs['Base Color'])
    return m


M = {
    'brick_a': wall_mat('brick_a', (0.32, 0.14, 0.085)),
    'brick_b': wall_mat('brick_b', (0.40, 0.20, 0.12)),
    'brick_c': wall_mat('brick_c', (0.50, 0.40, 0.25)),  # yellow brick
    'paint': wall_mat('paint', (0.62, 0.60, 0.55)),      # painted / rendered
    'civic': wall_mat('civic', (0.78, 0.76, 0.70), bay=2.4, storey=4.2, gap=0.55),   # the white town hall
    'stone': mat('stone', (0.42, 0.40, 0.35)),           # the church's pale stone
    'roof_tile': mat('roof_tile', (0.36, 0.11, 0.06)),
    'roof_slate': mat('roof_slate', (0.055, 0.06, 0.075), rough=0.6),
    'roof_light': mat('roof_light', (0.30, 0.30, 0.29)),
    'ground': mat('ground', (0.5, 0.5, 0.5), tex=os.path.join(SRC, 'ground.png')),
    'water': mat('water', (0.03, 0.08, 0.10), rough=0.08),
    'tree': mat('tree', (0.07, 0.13, 0.04)),
    'bridge': mat('bridge', (0.80, 0.80, 0.78), rough=0.5),
    'asphalt': mat('asphalt', (0.06, 0.06, 0.065), rough=0.9),
}
WALLS = ['brick_a', 'brick_b', 'brick_a', 'brick_c', 'paint', 'brick_b']


def new_obj(name, verts, faces, material, uvs=None):
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.update()
    if uvs is not None:
        uvl = me.uv_layers.new(name='UVMap')
        for poly in me.polygons:
            for li in poly.loop_indices:
                uvl.data[li].uv = uvs[me.loops[li].vertex_index]
    ob = bpy.data.objects.new(name, me)
    ob.data.materials.append(M[material])
    scene.collection.objects.link(ob)
    for p in me.polygons:
        p.use_smooth = False
    return ob


# ------------------------------------------------------------------ ground
gw, gh, gs = D['grid_w'], D['grid_h'], D['grid_step']
Z = D['ground']
verts, uvs, faces = [], [], []
for j in range(gh):
    for i in range(gw):
        x, y = X0 + i * gs, Y0 + j * gs
        verts.append((x, y, Z[j * gw + i]))
        uvs.append(((x - X0) / (X1 - X0), (y - Y0) / (Y1 - Y0)))
for j in range(gh - 1):
    for i in range(gw - 1):
        a = j * gw + i
        faces.append((a, a + 1, a + gw + 1, a + gw))
new_obj('ground', verts, faces, 'ground', uvs)


def ground_z(x, y):
    i = min(max((x - X0) / gs, 0), gw - 1.001)
    j = min(max((y - Y0) / gs, 0), gh - 1.001)
    i0, j0 = int(i), int(j)
    tx, ty = i - i0, j - j0
    z00, z10 = Z[j0 * gw + i0], Z[j0 * gw + i0 + 1]
    z01, z11 = Z[(j0 + 1) * gw + i0], Z[(j0 + 1) * gw + i0 + 1]
    return (z00 * (1 - tx) + z10 * tx) * (1 - ty) + (z01 * (1 - tx) + z11 * tx) * ty


# water plane
wz = D['water_z']
new_obj('water', [(X0, Y0, wz), (X1, Y0, wz), (X1, Y1, wz), (X0, Y1, wz)], [(0, 1, 2, 3)], 'water')

# ------------------------------------------------------------------ buildings
acc = {}


def add(key, vs, fs, uv=None):
    a = acc.setdefault(key, ([], [], []))
    base = len(a[0])
    a[0].extend(vs)
    a[1].extend(tuple(base + k for k in f) for f in fs)
    a[2].extend(uv if uv is not None else [(0.0, 0.0)] * len(vs))


for k, b in enumerate(D['buildings']):
    if b['kind'] in ('church', 'civic'):
        continue                    # modelled below from measured proportions
    B = [Vector(p) for p in b['b']]
    zb = b['zb']
    P = [Vector(p) for p in b['p']]
    zi = b['zi']
    nb = len(B)
    if nb < 3:
        continue
    pts2 = B + P
    zs = zb + zi
    edges = [(i, (i + 1) % nb) for i in range(nb)]
    try:
        oc, oe, of, ov, _, _ = delaunay_2d_cdt(pts2, edges, [list(range(nb))], 1, 1e-4, True)
    except Exception:
        continue
    rv = []
    for idx, c in enumerate(oc):
        src = ov[idx]
        if src:
            z = zs[src[0]]
        else:
            dmin = min(range(len(pts2)), key=lambda q: (pts2[q] - c).length_squared)
            z = zs[dmin]
        rv.append((c.x, c.y, z))
    roof_key = 'roof_' + b['roof']
    if b['kind'] == 'church':
        roof_key = 'roof_slate'
    add(roof_key, rv, [tuple(f) for f in of])
    wall_key = 'stone' if b['kind'] == 'church' else 'civic' if b['kind'] == 'civic' else WALLS[k % len(WALLS)]
    zg = b['zg'] - 0.6
    zg0 = b['zg']
    wv, wf, wuv = [], [], []
    u = 0.0
    for i in range(nb):
        j = (i + 1) % nb
        L = (B[j] - B[i]).length
        q = len(wv)
        wv += [(B[i].x, B[i].y, zg), (B[j].x, B[j].y, zg), (B[j].x, B[j].y, zb[j]), (B[i].x, B[i].y, zb[i])]
        wuv += [(u, zg - zg0), (u + L, zg - zg0), (u + L, zb[j] - zg0), (u, zb[i] - zg0)]
        wf.append((q, q + 1, q + 2, q + 3))
        u += L
    add(wall_key, wv, wf, wuv)

# ------------------------------------------------------------------ the two landmarks, from measured proportions
# (GRB outline, DHMV II heights, photos): simple massing in the style the kit would build them
def frame(origin, bearing_deg):
    e = Vector((math.sin(math.radians(bearing_deg)), math.cos(math.radians(bearing_deg))))
    w = Vector((-e.y, e.x))
    o = Vector(origin)

    def P(s, t, z):
        q = o + e * s + w * t
        return (q.x, q.y, z)
    return P


def box(key, P, s0, s1, t0, t1, z0, z1, uv=True):
    v = [P(s0, t0, z0), P(s1, t0, z0), P(s1, t1, z0), P(s0, t1, z0),
         P(s0, t0, z1), P(s1, t0, z1), P(s1, t1, z1), P(s0, t1, z1)]
    f = [(0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7)]
    if uv:
        L, Wd, H = s1 - s0, t1 - t0, z1 - z0
        vs, fs, uvs = [], [], []
        for (a, b_, c, d), (u0, u1) in zip(f[:4], [(0, L), (L, L + Wd), (L + Wd, 2 * L + Wd), (2 * L + Wd, 2 * L + 2 * Wd)]):
            q = len(vs)
            vs += [v[a], v[b_], v[c], v[d]]
            uvs += [(u0, 0), (u1, 0), (u1, H), (u0, H)]
            fs.append((q, q + 1, q + 2, q + 3))
        add(key, vs, fs, uvs)
    else:
        add(key, v, f)


def gable(key, P, s0, s1, t0, t1, z_eave, z_ridge, hip=0.0):
    tm = (t0 + t1) / 2
    v = [P(s0, t0, z_eave), P(s1, t0, z_eave), P(s1, t1, z_eave), P(s0, t1, z_eave),
         P(s0 + hip, tm, z_ridge), P(s1 - hip, tm, z_ridge)]
    add(key, v, [(0, 1, 5, 4), (2, 3, 4, 5), (1, 2, 5), (3, 0, 4)])


def prism(key, cx, cy, r, n, z0, z1, rot=0.0):
    v = [(cx + r * math.cos(rot + 2 * math.pi * i / n), cy + r * math.sin(rot + 2 * math.pi * i / n), z) for z in (z0, z1)
         for i in range(n)]
    f = [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)] + [tuple(range(2 * n - 1, n - 1, -1))]
    add(key, v, f)


def cone(key, cx, cy, r, n, z0, z1, rot=0.0):
    v = [(cx + r * math.cos(rot + 2 * math.pi * i / n), cy + r * math.sin(rot + 2 * math.pi * i / n), z0) for i in range(n)]
    v.append((cx, cy, z1))
    add(key, v, [(i, (i + 1) % n, n) for i in range(n)])


# Sint-Medarduskerk: axis bearing 72 deg (west tower -> east apse), 78 m long; nave ridge ~25 m, tower ~42 m square
# shaft, octagonal stage and spire (DSM top 72 m; the 1 m model clips the tip, so the tip is put at 74 m).
cg = -0.54                                       # church ground relative to the town hall ground
P = frame((-175.4, -98.6), 72.0)                 # origin = tower centre
box('stone', P, -4.8, 4.8, -4.8, 4.8, cg, cg + 40.0)
for sx in (-4.4, 4.4):
    for sy in (-4.4, 4.4):
        q = P(sx, sy, 0)
        prism('stone', q[0], q[1], 0.9, 6, cg + 40.0, cg + 44.0)
        cone('roof_slate', q[0], q[1], 0.9, 6, cg + 44.0, cg + 48.5)
tq = P(0, 0, 0)
prism('stone', tq[0], tq[1], 3.6, 8, cg + 40.0, cg + 47.0, rot=math.radians(22.5))
cone('roof_slate', tq[0], tq[1], 3.6, 8, cg + 47.0, cg + 74.0, rot=math.radians(22.5))
box('stone', P, 4.8, 54.0, -6.0, 6.0, cg, cg + 15.0)               # nave walls (clerestory)
gable('roof_slate', P, 4.8, 54.0, -6.4, 6.4, cg + 15.0, cg + 25.5)
for side in (-1, 1):                                               # aisles + side chapels
    t0, t1 = (6.0, 15.5) if side > 0 else (-15.5, -6.0)
    box('stone', P, 6.0, 52.0, t0, t1, cg, cg + 10.0)
    # lean-to roof from the aisle wall up against the nave
    a, b_ = (t1, t0) if side > 0 else (t0, t1)
    add('roof_slate', [P(6.0, a, cg + 10.0), P(52.0, a, cg + 10.0), P(52.0, b_, cg + 14.5), P(6.0, b_, cg + 14.5)],
        [(0, 1, 2, 3)])
box('stone', P, 30.0, 40.0, -21.0, 21.0, cg, cg + 15.0)            # transept
gable('roof_slate', P, 30.0, 40.0, -21.5, 21.5, cg + 15.0, cg + 24.0)
add('roof_slate', [P(30.0, -21.5, cg + 15.0), P(40.0, -21.5, cg + 15.0), P(35.0, -21.5, cg + 24.0)], [(0, 1, 2)])
# the apse: a seven-sided choir with an ambulatory ring, conical roofs
ac = P(54.0, 0.0, 0)
for r, z1, zr in ((13.5, 9.0, 13.0), (6.4, 17.0, 25.5)):
    n = 14
    vs = []
    for i in range(n // 2 + 1):
        ang = math.radians(72.0) - math.pi / 2 + math.pi * i / (n // 2)
        vs.append((ac[0] + r * math.sin(ang), ac[1] + r * math.cos(ang)))
    q = len(vs)
    wall = [(x, y, cg) for x, y in vs] + [(x, y, cg + z1) for x, y in vs]
    add('stone', wall, [(i, i + 1, q + i + 1, q + i) for i in range(q - 1)])
    roof = [(x, y, cg + z1) for x, y in vs] + [(ac[0], ac[1], cg + zr)]
    add('roof_slate', roof, [(i, i + 1, q) for i in range(q - 1)])

# Town hall: an L-shaped classicist block. Square wing: 32 m along the square (NE front), 12 m deep, cornice ~9.5 m,
# slate hipped roof ~13 m. Leiestraat wing: 21.5 m, one storey taller.
P = frame((29.9, -0.2), 315.2)                   # along the square front, from the east corner to the north corner
box('civic', P, 0.0, 32.4, 0.0, 12.0, -0.4, 9.5)
gable('roof_slate', P, 0.0, 32.4, -0.4, 12.4, 9.5, 13.2, hip=6.0)
P = frame((29.9, -0.7), 227.8)                   # along Leiestraat, from the east corner to the south-west
box('civic', P, 0.0, 21.5, -12.0, 0.0, -0.6, 11.0)
gable('roof_slate', P, 0.0, 21.5, -12.4, 0.4, 11.0, 14.6, hip=6.0)
P = frame((-19.5, 3.2), 155.9)                   # rear wing along the back lane
box('paint', P, 0.0, 27.4, 0.0, 8.0, -0.4, 7.0)
gable('roof_slate', P, 0.0, 27.4, -0.3, 8.3, 7.0, 10.0)

for key, (vs, fs, uv) in acc.items():
    ob = new_obj('bld_' + key, vs, fs, key, uv)
    if key.startswith('roof'):
        bm = bmesh.new()
        bm.from_mesh(ob.data)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bm.to_mesh(ob.data)
        bm.free()

# ------------------------------------------------------------------ trees (low-poly blobs)
bm = bmesh.new()
for x, y, zg, h in D['trees']:
    if not (X0 + 30 < x < X1 - 30 and Y0 + 30 < y < Y1 - 30):
        pass
    r = min(max(h * 0.32, 1.6), 5.0)
    res = bmesh.ops.create_icosphere(bm, subdivisions=1, radius=r)
    bmesh.ops.translate(bm, verts=res['verts'], vec=Vector((x, y, zg + h - r)))
me = bpy.data.meshes.new('trees')
bm.to_mesh(me)
bm.free()
tob = bpy.data.objects.new('trees', me)
tob.data.materials.append(M['tree'])
scene.collection.objects.link(tob)

# ------------------------------------------------------------------ the road bridge (2017 crossing: deck + two inclined white masts)
for br in D['bridges']:
    if br['name'] != 'Brug van Wervik':
        continue
    ring = [Vector(p) for p in br['ring'][:-1]]
    top, bot = 17.25 - D['z_ref'], 15.9 - D['z_ref']
    n = len(ring)
    vs = [(p.x, p.y, top) for p in ring] + [(p.x, p.y, bot) for p in ring]
    fs = [tuple(range(n)), tuple(range(2 * n - 1, n - 1, -1))]
    fs += [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    new_obj('bridge_deck', vs, fs[1:], 'bridge')
    new_obj('bridge_road', [(p.x, p.y, top) for p in ring], [fs[0]], 'asphalt')
    # axis of the deck
    c = sum(ring, Vector((0, 0))) / n
    far = max(ring, key=lambda p: (p - c).length)
    ax = (far - c).normalized()
    if ax.y > 0:
        ax = -ax                        # point south
    side = Vector((-ax.y, ax.x))
    south = c + ax * (br['length'] * 0.42)
    for s in (-1, 1):
        base = south + side * s * (br['width'] * 0.45)
        tip = base - ax * 7.0
        b3 = Vector((base.x, base.y, top))
        t3 = Vector((tip.x, tip.y, top + 11.0))
        d = t3 - b3
        bpy.ops.mesh.primitive_cylinder_add(vertices=8, radius=0.35, depth=d.length, location=(b3 + t3) / 2)
        m_ = bpy.context.active_object
        m_.rotation_euler = d.to_track_quat('Z', 'Y').to_euler()
        m_.data.materials.append(M['bridge'])
        # parapet beam along the deck edge
        e0 = c + ax * (br['length'] * 0.5) + side * s * (br['width'] * 0.45)
        e1 = c - ax * (br['length'] * 0.5) + side * s * (br['width'] * 0.45)
        mid = (e0 + e1) / 2
        bpy.ops.mesh.primitive_cube_add(size=1, location=(mid.x, mid.y, top + 0.55))
        bb = bpy.context.active_object
        bb.scale = ((e1 - e0).length, 0.3, 1.1)
        bb.rotation_euler = (0, 0, math.atan2((e1 - e0).y, (e1 - e0).x))
        bb.data.materials.append(M['bridge'])
        # stay from the mast tip to the deck, 25 m north
        anchor = Vector((*(base - ax * 25.0), top + 1.0))
        d2 = anchor - t3
        bpy.ops.mesh.primitive_cylinder_add(vertices=6, radius=0.06, depth=d2.length, location=(t3 + anchor) / 2)
        st = bpy.context.active_object
        st.rotation_euler = d2.to_track_quat('Z', 'Y').to_euler()
        st.data.materials.append(M['bridge'])

# ------------------------------------------------------------------ world, sun, render settings
world = bpy.data.worlds.new('sky')
scene.world = world
world.use_nodes = True
bg = next(n for n in world.node_tree.nodes if n.type == 'BACKGROUND')
bg.inputs['Color'].default_value = (0.42, 0.58, 0.85, 1.0)
bg.inputs['Strength'].default_value = 0.9
sun_data = bpy.data.lights.new('sun', 'SUN')
sun_data.energy = 3.6
sun_data.angle = math.radians(1.5)
sun_data.color = (1.0, 0.95, 0.88)
sun = bpy.data.objects.new('sun', sun_data)
scene.collection.objects.link(sun)
AZ, EL = math.radians(125), math.radians(34)      # sun from the east-south-east (morning)
dvec = -Vector((math.sin(AZ) * math.cos(EL), math.cos(AZ) * math.cos(EL), math.sin(EL)))
sun.rotation_euler = dvec.to_track_quat('-Z', 'Y').to_euler()

try:
    scene.render.engine = 'CYCLES'
except TypeError:
    pass
scene.cycles.samples = SAMPLES
scene.cycles.use_denoising = True
scene.cycles.device = 'CPU'
scene.render.resolution_x, scene.render.resolution_y = 1500, 1000
scene.render.film_transparent = False
scene.render.image_settings.file_format = 'PNG'

cam_data = bpy.data.cameras.new('cam')
cam_data.sensor_fit = 'HORIZONTAL'
cam_data.clip_start = 0.1
cam_data.clip_end = 5000
cam = bpy.data.objects.new('cam', cam_data)
scene.collection.objects.link(cam)
scene.camera = cam

VIEW_DEFS = {
    # name: (x, y, eye z or None for ground + 1.7, heading, pitch, hfov)
    'square': (47.0, 41.0, None, 222.0, 6.0, 90.0),
    'church': (-64.7, -78.9, None, 255.0, 12.0, 90.0),
    'bridge': (-16.0, -149.3, 17.25 - D['z_ref'] + 1.7, 330.0, 8.0, 95.0),
    'aerial': (160.0, -330.0, 150.0, 315.0, -24.0, 70.0),
}
for v in VIEWS:
    x, y, z, head, pitch, hfov = VIEW_DEFS[v]
    if z is None:
        z = ground_z(x, y) + 1.7
    cam.location = (x, y, z)
    cam.rotation_euler = (math.radians(90 + pitch), 0, math.radians(-head))
    cam_data.angle = math.radians(hfov)
    scene.render.filepath = os.path.join(OUT, f'blockout_{v}.png')
    bpy.ops.render.render(write_still=True)
    print('rendered', v, scene.render.filepath)
if '--save' in opts:
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, 'wervik_centre_blockout.blend'))
