"""Shared Blender helpers for the extension rebuild: the extension's own texture families, mesh primitives with
metre UVs and matching convex collision. Design frame: metres, X east, Y north, Z up.

Import-safe: no scene changes at import time.
"""
import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent)]
import common as C  # noqa: E402

TEX = HERE / 'textures'
MANIFEST = json.loads((TEX / 'manifest.json').read_text(encoding='utf8'))['materials'] if (TEX / 'manifest.json').exists() else {}
CACHE = {}


def reset():
    CACHE.clear()


def tm(name, phys, family=None, tint=(1, 1, 1), rough=None, metal=None, alpha_clip=False, emission=None,
       normal_strength=.8, v2=None):
    """Material M_EXT_<name> on one of the extension texture families (or a v2 family with v2=...).

    Exporter-supported nodes only: base colour texture multiplied by a constant tint, tangent normal map, ORM
    (occlusion through the glTF settings group). `height_source`/`height_range_m` extras feed the game's kit
    parallax like the v2 materials. alpha_clip exports alphaMode MASK at .5.
    """
    key = (name, phys, family, tuple(tint), rough, metal, alpha_clip, v2)
    if key in CACHE and CACHE[key].name in bpy.data.materials:
        return CACHE[key]
    if v2:
        m = C.material(name, phys, v2, tint, rough=rough if rough is not None else .75, metal=metal or 0)
        m.name = 'M_EXT_' + name
        CACHE[key] = m
        return m
    e = MANIFEST.get(family) if family else None
    m = C.bc.material('M_EXT_' + name, tint, rough if rough is not None else (e['roughness'] if e else .75),
                      metal if metal is not None else (e['metalness'] if e else 0))
    m['phys'] = phys
    m['repeat_m'] = e['repeat_m'] if e else 1
    if e:
        nt = m.node_tree
        p = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
        for kind, space in (('albedo', 'sRGB'), ('normal', 'Non-Color'), ('orm', 'Non-Color')):
            path = TEX / e['maps'][kind]
            ti = nt.nodes.new('ShaderNodeTexImage')
            ti.image = bpy.data.images.load(str(path), check_existing=True)
            ti.image.colorspace_settings.name = space
            if kind == 'albedo':
                mix = nt.nodes.new('ShaderNodeMix')
                mix.data_type = 'RGBA'
                mix.blend_type = 'MULTIPLY'
                mix.inputs[0].default_value = 1
                mix.inputs[7].default_value = (*tint, 1)
                nt.links.new(ti.outputs['Color'], mix.inputs[6])
                nt.links.new(mix.outputs[2], p.inputs['Base Color'])
                if alpha_clip:
                    gt = nt.nodes.new('ShaderNodeMath')
                    gt.operation = 'GREATER_THAN'
                    gt.inputs[1].default_value = .5
                    nt.links.new(ti.outputs['Alpha'], gt.inputs[0])
                    nt.links.new(gt.outputs[0], p.inputs['Alpha'])
                    try:
                        m.blend_method = 'CLIP'
                    except (AttributeError, TypeError):
                        pass
                    m['alpha_mode'] = 'MASK'
            elif kind == 'normal':
                nm = nt.nodes.new('ShaderNodeNormalMap')
                nm.inputs['Strength'].default_value = normal_strength
                nt.links.new(ti.outputs['Color'], nm.inputs['Color'])
                nt.links.new(nm.outputs['Normal'], p.inputs['Normal'])
            else:
                sep = nt.nodes.new('ShaderNodeSeparateColor')
                nt.links.new(ti.outputs['Color'], sep.inputs['Color'])
                if rough is None:
                    nt.links.new(sep.outputs['Green'], p.inputs['Roughness'])
                nt.links.new(sep.outputs['Blue'], p.inputs['Metallic'])
                group = bpy.data.node_groups.get('glTF Material Output')
                if not group:
                    from io_scene_gltf2.blender.com.material_helpers import create_settings_group
                    group = create_settings_group('glTF Material Output')
                gn = nt.nodes.new('ShaderNodeGroup')
                gn.node_tree = group
                nt.links.new(sep.outputs['Red'], gn.inputs['Occlusion'])
        m['height_source'] = str(TEX / e['maps']['height'])
        m['height_range_m'] = e['height_range_m']
        m['white_is_high'] = True
        m['texture_family'] = family
    if emission:
        p = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
        p.inputs['Emission Color'].default_value = (*emission[0], 1)
        p.inputs['Emission Strength'].default_value = emission[1]
    CACHE[key] = m
    return m


def plain(name, phys, colour, rough=.7, metal=0, alpha=1):
    m = C.bc.material('M_EXT_' + name, colour, rough, metal, alpha=alpha)
    m['phys'] = phys
    m['repeat_m'] = 1
    return m


def _uv_box(ob, repeat, offset=(0, 0)):
    me = ob.data
    layer = me.uv_layers[0] if me.uv_layers else me.uv_layers.new(name='UVMap')
    for face in me.polygons:
        axis = max(range(3), key=lambda k: abs(face.normal[k]))
        a, b = [k for k in range(3) if k != axis]
        for li in face.loop_indices:
            co = me.vertices[me.loops[li].vertex_index].co
            layer.data[li].uv = ((co[a] + offset[0]) / repeat, (co[b] + offset[1]) / repeat)


def mesh(name, verts, faces, mat, parent=None, uv='box', repeat=None, smooth=None):
    me = bpy.data.meshes.new(name)
    me.from_pydata([tuple(v) for v in verts], [], [tuple(f) for f in faces])
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    C.bc.assign(ob, mat)
    if uv == 'box':
        me.uv_layers.new(name='UVMap')
        _uv_box(ob, repeat or mat.get('repeat_m', 1))
    if smooth:
        C.bc.shade_smooth(ob, smooth)
    if parent:
        ob.parent = parent
    return ob


BOX_FACES = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]


def box_verts(lo, hi):
    a, b, c = lo
    d, e, f = hi
    return [(a, b, c), (d, b, c), (d, e, c), (a, e, c), (a, b, f), (d, b, f), (d, e, f), (a, e, f)]


def box(name, lo, hi, mat, parent=None, col=None, bevel=0.0, kind='solid', walkable=True, repeat=None):
    """Axis box in the parent's (or world) frame. col: phys id for a matching COL_ volume (None = no collision,
    True = the material's phys)."""
    lo, hi = list(lo), list(hi)
    if bevel:
        bm = bmesh.new()
        bmesh.ops.create_cube(bm, size=1)
        size = [hi[k] - lo[k] for k in range(3)]
        bmesh.ops.scale(bm, vec=Vector(size), verts=bm.verts)
        width = min(bevel, min(size) * .3)
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=width, segments=1, affect='EDGES', clamp_overlap=True)
        bmesh.ops.translate(bm, vec=Vector([(hi[k] + lo[k]) / 2 for k in range(3)]), verts=bm.verts)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        me = bpy.data.meshes.new(name)
        bm.to_mesh(me)
        bm.free()
        ob = bpy.data.objects.new(name, me)
        bpy.context.scene.collection.objects.link(ob)
        C.bc.assign(ob, mat)
        me.uv_layers.new(name='UVMap')
        _uv_box(ob, repeat or mat.get('repeat_m', 1))
        C.bc.shade_smooth(ob, 35)
        if parent:
            ob.parent = parent
    else:
        ob = mesh(name, box_verts(lo, hi), BOX_FACES, mat, parent, repeat=repeat)
    if col:
        phys = mat['phys'] if col is True else col
        co = C.col_box(name, lo, hi, phys, kind, walkable)
        co.parent = parent
        ob['collision'] = co.name
    return ob


def oriented_box(name, centre, size, yaw_deg, mat, parent=None, col=None, z_rot=None, pitch_deg=0, roll_deg=0,
                 kind='solid', walkable=True, repeat=None):
    """Box of `size` (local x, y, z) centred at `centre`, turned by yaw (and optional pitch/roll)."""
    R = (Matrix.Rotation(math.radians(yaw_deg), 4, 'Z') @ Matrix.Rotation(math.radians(pitch_deg), 4, 'X')
         @ Matrix.Rotation(math.radians(roll_deg), 4, 'Y'))
    sx, sy, sz = [s / 2 for s in size]
    local = box_verts((-sx, -sy, -sz), (sx, sy, sz))
    verts = [tuple(Vector(centre) + (R @ Vector(v).to_4d()).to_3d()) for v in local]
    ob = mesh(name, verts, BOX_FACES, mat, parent, repeat=repeat)
    if col:
        phys = mat['phys'] if col is True else col
        co = C.col_mesh(name, verts, BOX_FACES, phys, kind, walkable)
        co.parent = parent
        ob['collision'] = co.name
    return ob


def tube(name, a, b, radius, mat, parent=None, sides=8, col=None, cap=True, uv_repeat=None):
    """Round bar from a to b (prism with `sides`), UV U around, V along (metres / repeat)."""
    a, b = Vector(a), Vector(b)
    axis = (b - a)
    length = axis.length
    rot = axis.to_track_quat('Z', 'Y').to_matrix()
    rep = uv_repeat or mat.get('repeat_m', 1)
    circ = 2 * math.pi * radius
    verts, uvs = [], []
    for end in (0, 1):
        for k in range(sides + 1):
            t = 2 * math.pi * (k + .5) / sides
            verts.append(tuple(a + axis * end + rot @ Vector((math.cos(t) * radius, math.sin(t) * radius, 0))))
            uvs.append((k / sides * circ / rep, end * length / rep))
    ring = sides + 1
    faces = [(k, k + 1, ring + k + 1, ring + k) for k in range(sides)]
    if cap:
        faces += [tuple(reversed(range(sides))), tuple(range(ring, ring + sides))]
    ob = mesh(name, verts, faces, mat, parent, uv=None)
    layer = ob.data.uv_layers.new(name='UVMap')
    for f in ob.data.polygons:
        for li in f.loop_indices:
            vi = ob.data.loops[li].vertex_index
            if f.index >= sides:
                co = Vector(verts[vi]) - (a if vi < ring else b)
                layer.data[li].uv = (co.x / rep, co.y / rep)
            else:
                layer.data[li].uv = uvs[vi]
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bm.to_mesh(ob.data)
    bm.free()
    C.bc.shade_smooth(ob, 50)
    if col:
        phys = mat['phys'] if col is True else col
        hull = [verts[k] for k in range(ring) if k < sides] + [verts[ring + k] for k in range(sides)]
        hull_collision(name, hull, phys, parent)
        ob['collision'] = 'COL_' + name
    return ob


def tapered(name, points, radii, mat, parent=None, sides=7, uv_repeat=1.0):
    """A bent, tapering limb through `points` with per-point `radii` (tree trunks and branches). One mesh, smooth,
    U around the circumference and V along the length, both in metres / uv_repeat."""
    pts = [Vector(p) for p in points]
    verts = []
    faces = []
    uvs = []
    run = 0.0
    frames = []
    for i, p in enumerate(pts):
        d = (pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]).normalized()
        frames.append(d.to_track_quat('Z', 'Y').to_matrix())
    for i, (p, r, R) in enumerate(zip(pts, radii, frames)):
        if i:
            run += (p - pts[i - 1]).length
        for k in range(sides + 1):
            t = 2 * math.pi * k / sides
            verts.append(tuple(p + R @ Vector((math.cos(t) * r, math.sin(t) * r, 0))))
            uvs.append((k / sides * 2 * math.pi * max(radii[0], .05) / uv_repeat, run / uv_repeat))
    ring = sides + 1
    for i in range(len(pts) - 1):
        for k in range(sides):
            faces.append((i * ring + k, i * ring + k + 1, (i + 1) * ring + k + 1, (i + 1) * ring + k))
    tip = len(verts)
    verts.append(tuple(pts[-1] + frames[-1] @ Vector((0, 0, radii[-1] * .6))))
    uvs.append((0, (run + radii[-1]) / uv_repeat))
    for k in range(sides):
        faces.append(((len(pts) - 1) * ring + k, (len(pts) - 1) * ring + k + 1, tip))
    ob = mesh(name, verts, faces, mat, parent, uv=None)
    layer = ob.data.uv_layers.new(name='UVMap')
    for f in ob.data.polygons:
        for li in f.loop_indices:
            layer.data[li].uv = uvs[ob.data.loops[li].vertex_index]
    for poly in ob.data.polygons:
        poly.use_smooth = True
    return ob


def join(objects, name):
    objects = [o for o in objects if o]
    if len(objects) == 1:
        objects[0].name = name
        return objects[0]
    bpy.ops.object.select_all(action='DESELECT')
    for o in objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]
    bpy.ops.object.join()
    ob = bpy.context.view_layer.objects.active
    ob.name = name
    return ob


def transform_object(ob, matrix):
    ob.data.transform(matrix)
    ob.data.update()
    return ob


def col_oriented(name, centre, size, yaw_deg, phys, parent=None, kind='solid', walkable=True):
    R = Matrix.Rotation(math.radians(yaw_deg), 3, 'Z')
    sx, sy, sz = [s / 2 for s in size]
    verts = [tuple(Vector(centre) + R @ Vector(v)) for v in box_verts((-sx, -sy, -sz), (sx, sy, sz))]
    co = C.col_mesh(name, verts, BOX_FACES, phys, kind, walkable)
    co.parent = parent
    return co


def hull_collision(name, points, phys, parent=None, kind='solid', walkable=True):
    bm = bmesh.new()
    vs = [bm.verts.new(p) for p in points]
    bmesh.ops.convex_hull(bm, input=vs, use_existing_faces=False)
    unused = [v for v in bm.verts if not v.link_faces]
    if unused:
        bmesh.ops.delete(bm, geom=unused, context='VERTS')
    bm.verts.index_update()
    verts = [tuple(v.co) for v in bm.verts]
    faces = [tuple(v.index for v in f.verts) for f in bm.faces]
    bm.free()
    co = C.col_mesh(name, verts, faces, phys, kind, walkable)
    co.parent = parent
    return co


def vertex_colour(ob, fn, name='Col'):
    """Corner float colour from fn(world_position) -> (r, g, b, a)."""
    ca = ob.data.color_attributes.new(name=name, type='FLOAT_COLOR', domain='CORNER')
    mw = ob.matrix_world
    for f in ob.data.polygons:
        for li in f.loop_indices:
            ca.data[li].color = fn(mw @ ob.data.vertices[ob.data.loops[li].vertex_index].co)
    ob.data.color_attributes.active_color = ca
    return ca


def relink_missing_images():
    """The house kit's interior maps live in an untracked source cache; the same files ship with the original kit."""
    import os
    for im in bpy.data.images:
        if im.source == 'FILE' and im.filepath and not os.path.exists(bpy.path.abspath(im.filepath)):
            alt = C.ROOT / 'assets/maps/showhome/kit/textures' / Path(im.filepath.replace(chr(92), '/')).name
            if alt.exists():
                im.filepath = str(alt)
                im.reload()
