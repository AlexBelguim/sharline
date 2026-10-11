"""Shared helpers and the three set styles for the house furniture sets (2026-10-11).

Built on the second-pass rebuild helpers (assets/props/rebuilds/build_rebuilds.py, imported as RB) and the v3 library
(assets/maps/showhome_v3/build_library.py as BL, common.py as C): the same bevelled parts, v2 painted textures,
COL_ volumes with phys, OPEN_* parts with their pivot on the real hinge, LOOT_SLOT_n empties and the glb + lod1 +
collision.json + metadata.json export (BL.save_prop).

Conventions (every prop): metres, front at -Y, pivot at the base centre on Z = 0.
- Floor kitchen units: the back face is at y = +0.30 and the worktop front at y = -0.32, so a run along a wall shares
  one pivot y (wall y - 0.30). Worktop top at Z = 0.90. Widths are multiples of 0.3 m (0.6 standard, 0.9 doubles).
- Wall-mounted props (`mount` = wall): the back face at y = 0, the lowest point at Z = 0; `mount_z_m` is the suggested
  height of that lowest point above the floor (wall units 1.45 m, so their tops line up with the 2.2 m tall units).
- Ceiling props (`mount` = ceiling): the pivot is the ceiling mount point and the fixture hangs below Z = 0.
- Lights: a KHR_lights_punctual point light named LIGHT_<n> at the bulb (warm colour, range set, no shadows), plus an
  emissive bulb, diffuser or shade material.
"""
import json
import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "assets/props/rebuilds"))
import build_rebuilds as RB  # noqa: E402

C, BL = RB.C, RB.BL
TEX = HERE / "textures"
WARM = (1.0, 0.80, 0.58)          # ~2700 K
WARM_OUT = (1.0, 0.84, 0.64)      # outdoor lantern
NEUTRAL = (1.0, 0.92, 0.80)       # garage LED, still warm-ish

# Linear means of the shared detail images, so a palette albedo can be hit exactly: tint = albedo / mean.
TEXMEAN = {
    "picket_wood_white": (.760, .708, .610), "truck_paint_white": (.800, .738, .701), "fibercement_panel": (.70, .70, .70),
    "concrete_smooth": (.447, .378, .343), "wood_boards_stained": (.087, .065, .054), "cardboard": (.632, .373, .18),
    "metal_scaffold_tube": (.123, .104, .112),
}
DETAILMEAN = .41                  # art/textures/*.png are neutral greys of about 0.41 linear


def R():
    return RB.R


# ============================================================================================== exports with lights
_export_glb = C.export_glb


def _export_with_lights(path, obs):
    lights = [o for o in bpy.context.scene.objects if o.type == "LIGHT" and o not in obs]
    _export_glb(path, list(obs) + lights)


C.export_glb = _export_with_lights


# ============================================================================================== materials
def mat(key, name, phys, tex=None, albedo=(.5, .5, .5), rough=.7, metal=0.0, alpha=1.0, emission=None, strength=0.0,
        detail=None, grain=False):
    """Register BL.M[key]. `tex` is a v2 texture family (its tint is solved for the linear `albedo`), `detail` an
    art/textures greyscale detail image, `emission` an emissive colour (strength in Blender units, exported as
    KHR_materials_emissive_strength)."""
    if detail:
        tint = tuple(min(1.0, a / DETAILMEAN) for a in albedo)
        m = BL.tex_material(name, phys, detail, tint, rough)
    elif tex:
        mean = TEXMEAN[tex]
        tint = tuple(min(1.0, a / b) for a, b in zip(albedo, mean))
        m = C.material(name, phys, tex, tint, rough, metal, alpha)
    else:
        m = C.material(name, phys, None, albedo, rough, metal, alpha)
    p = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    if metal and (detail or tex):
        p.inputs["Metallic"].default_value = metal
        for link in list(m.node_tree.links):
            if link.to_socket == p.inputs["Metallic"]:
                m.node_tree.links.remove(link)
    if detail and rough is not None:
        p.inputs["Roughness"].default_value = rough
    if emission:
        p.inputs["Emission Color"].default_value = (*emission, 1)
        p.inputs["Emission Strength"].default_value = strength or 3.0
    m["grain"] = bool(grain)
    BL.M[key] = m
    return m


def image_material(key, name, phys, image_path, rough=.9, repeat=1.0):
    """A material whose base colour is a project texture made for these sets (a rug pattern, wall tiles)."""
    m = C.material(name, phys, None, (1, 1, 1), rough)
    nt = m.node_tree
    p = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    ti = nt.nodes.new("ShaderNodeTexImage")
    ti.image = bpy.data.images.load(str(image_path), check_existing=True)
    nt.links.new(ti.outputs["Color"], p.inputs["Base Color"])
    m["repeat_m"] = repeat
    m["grain"] = False
    BL.M[key] = m
    return m


# ============================================================================================== geometry
def grain(ob, axis, rep=None):
    """UVs in metres with V along `axis`, so the wood's painted grain runs with the board."""
    me = ob.data
    ax = Vector(axis).normalized()
    if rep is None:
        rep = me.materials[0].get("repeat_m", 1) if me.materials else 1
    e1 = ax.orthogonal().normalized()
    e2 = ax.cross(e1)
    layer = me.uv_layers[0] if me.uv_layers else me.uv_layers.new(name="UVMap")
    for f in me.polygons:
        n = f.normal
        if abs(n.dot(ax)) > .7:
            a, b = e1, e2
        else:
            a, b = n.cross(ax).normalized(), ax
        for li in f.loop_indices:
            co = me.vertices[me.loops[li].vertex_index].co
            layer.data[li].uv = (co.dot(a) / rep, co.dot(b) / rep)
    return ob


def _auto_grain(ob, size, mat_key):
    m = BL.M[mat_key]
    if m.get("grain"):
        k = max(range(3), key=lambda i: size[i])
        grain(ob, [(1, 0, 0), (0, 1, 0), (0, 0, 1)][k])
    return ob


def bx(name, lo, hi, mat_key, bevel=.004, col=None, parent=None, g=None):
    """Axis box between two corners (in the parent's frame), grain along its longest side for wood materials.
    col: None | True (the material's phys) | a phys id."""
    ob = RB.box(name, lo, hi, mat_key, bevel, col, parent)
    size = [abs(a - b) for a, b in zip(lo, hi)]
    if g is not None:
        grain(ob, g)
    else:
        _auto_grain(ob, size, mat_key)
    return ob


def ob_box(name, size, mtx, mat_key, bevel=.004, col=None, parent=None, segments=1):
    """A box of `size` centred on the origin, moved by `mtx`."""
    if segments == 1:
        ob = RB.obox(name, size, mtx, mat_key, bevel, col, parent)
    else:
        ob = C.bc.box(name, tuple(size), loc=(0, 0, 0), mat=BL.M[mat_key], bevel=min(bevel, min(size) * .45),
                      segments=segments, smooth=40)
        C.apply(ob)
        ob.data.transform(mtx)
        ob.parent = parent or R()
        if col:
            co = C.col_mesh(name, RB.box_corners(size, mtx), RB.BOX_FACES, col if isinstance(col, str) else RB.phys_of(mat_key))
            co.parent = parent or R()
    _auto_grain(ob, size, mat_key)
    return ob


def at(loc, rz=0.0, rx=0.0, ry=0.0):
    return RB.at(loc, rz, rx, ry)


def cyl(name, r, depth, loc, mat_key, axis="Z", verts=16, bevel=0.0, r2=None, parent=None, mtx=None):
    return RB.cyl(name, r, depth, loc, mat_key, axis, verts, bevel, r2, parent, mtx)


def colbox(name, lo, hi, phys, parent=None, walkable=True, kind="solid"):
    return RB.colbox(name, lo, hi, phys, parent, walkable, kind)


def col_obox(name, size, mtx, phys, parent=None):
    co = C.col_mesh(name, RB.box_corners(size, mtx), RB.BOX_FACES, phys)
    co.parent = parent or R()
    return co


def mesh_obj(name, verts, faces, mat_key, parent=None, smooth=35, bevel=0.0):
    ob = C.mesh(name, verts, faces, BL.M[mat_key], None)
    ob.parent = parent or R()
    rep = BL.M[mat_key].get("repeat_m", 1)
    if rep != 1:
        for loop in ob.data.uv_layers[0].data:
            loop.uv /= rep
    RB.finish_mesh(ob, bevel, smooth)
    return ob


def prism(name, pts, axis, a0, a1, mat_key, bevel=0.0, col=None, parent=None, mtx=None):
    return RB.prism(name, pts, axis, a0, a1, mat_key, bevel, col, parent, mtx)


def lathe(name, profile, mat_key, segs=24, parent=None, centre=(0, 0), mtx=None, smooth=50):
    ob = RB.lathe(name, profile, mat_key, segs, parent, centre)
    if mtx is not None:
        ob.data.transform(mtx)
    if smooth != 50:
        C.bc.shade_smooth(ob, smooth)
    return ob


def ring_lathe(name, prof, mat_key, segs=24, parent=None, mtx=None):
    """Revolve a closed cross-section loop [(r, z), ...] round Z: a ring (a toilet seat, a lamp band)."""
    n = len(prof)
    verts = []
    for r, z in prof:
        for k in range(segs):
            a = 2 * math.pi * k / segs
            verts.append((r * math.cos(a), r * math.sin(a), z))
    faces = []
    for j in range(n):
        j2 = (j + 1) % n
        for k in range(segs):
            q = (k + 1) % segs
            faces.append((j * segs + k, j * segs + q, j2 * segs + q, j2 * segs + k))
    if mtx is not None:
        verts = [tuple(mtx @ Vector(v)) for v in verts]
    return mesh_obj(name, verts, faces, mat_key, parent, smooth=60)


def tube(name, pts, r, mat_key, sides=8, parent=None, caps=True):
    """A round tube along a polyline (one radius, or one per point)."""
    pts = [Vector(p) for p in pts]
    n = len(pts)
    rs = list(r) if isinstance(r, (list, tuple)) else [r] * n
    verts, ref = [], None
    for i in range(n):
        if i == 0:
            d = pts[1] - pts[0]
        elif i == n - 1:
            d = pts[-1] - pts[-2]
        else:
            d = (pts[i + 1] - pts[i]).normalized() + (pts[i] - pts[i - 1]).normalized()
        d.normalize()
        if ref is None:
            ref = d.orthogonal()
        ref = (ref - d * ref.dot(d)).normalized()
        b = d.cross(ref)
        scale = 1.0
        if 0 < i < n - 1:
            scale = 1 / max(.5, d.dot((pts[i + 1] - pts[i]).normalized()))
        for k in range(sides):
            a = 2 * math.pi * k / sides
            verts.append(tuple(pts[i] + (ref * math.cos(a) + b * math.sin(a)) * rs[i] * scale))
    faces = []
    for i in range(n - 1):
        for k in range(sides):
            faces.append((i * sides + k, i * sides + (k + 1) % sides, (i + 1) * sides + (k + 1) % sides, (i + 1) * sides + k))
    if caps:
        faces += [tuple(reversed(range(sides))), tuple(range((n - 1) * sides, n * sides))]
    return mesh_obj(name, verts, faces, mat_key, parent, smooth=60)


def arc_pts(centre, r, a0, a1, n, plane="XZ"):
    """Points on a circular arc (degrees) in the given plane through `centre`."""
    cx, cy, cz = centre
    out = []
    for k in range(n + 1):
        a = math.radians(a0 + (a1 - a0) * k / n)
        u, v = r * math.cos(a), r * math.sin(a)
        out.append({"XZ": (cx + u, cy, cz + v), "YZ": (cx, cy + u, cz + v), "XY": (cx + u, cy + v, cz)}[plane])
    return out


def soft(name, size, mtx, mat_key, bevel=.04, segments=2, parent=None):
    """A rounded cushion / mattress block."""
    return ob_box(name, size, mtx, mat_key, bevel, None, parent, segments)


def pillow(name, size, mtx, mat_key, parent=None, levels=2, sag=0.0):
    """A soft pillow: a subdivided box (rounded, tapering edges), optionally sagging in the middle."""
    ob = C.bc.box(name, (1, 1, 1), loc=(0, 0, 0), mat=BL.M[mat_key], bevel=0, segments=1, smooth=180)
    m = ob.modifiers.new("Sub", "SUBSURF")
    m.levels = levels
    m.render_levels = levels
    C.apply(ob)
    sx, sy, sz = size
    for v in ob.data.vertices:
        x, y, z = v.co
        r = min(1.0, (abs(x) * 2) ** 2 + (abs(y) * 2) ** 2)
        v.co = Vector((x * sx * 1.25, y * sy * 1.25, z * sz * 1.3 * (1 - .35 * r) - sag * (1 - r)))
    ob.data.transform(mtx)
    ob.parent = parent or R()
    C.bc.shade_smooth(ob, 180)
    if ob.data.uv_layers:
        ob.data.uv_layers.remove(ob.data.uv_layers[0])
    C.uv(ob, BL.M[mat_key].get("repeat_m", 1))
    return ob


def sheet(name, mat_key, nx, ny, fn, thick=.02, parent=None, uv_fn=None, smooth=60):
    """A cloth sheet: a grid of (i/nx, j/ny) mapped by fn(s, t) -> (x, y, z), thickened downward along the normal into
    a closed shell (top, bottom and rim). uv_fn(s, t) -> (u, v) for the top and bottom (default: metres)."""
    top = [[Vector(fn(i / nx, j / ny)) for i in range(nx + 1)] for j in range(ny + 1)]
    nrm = [[None] * (nx + 1) for _ in range(ny + 1)]
    for j in range(ny + 1):
        for i in range(nx + 1):
            a = top[j][min(i + 1, nx)] - top[j][max(i - 1, 0)]
            b = top[min(j + 1, ny)][i] - top[max(j - 1, 0)][i]
            n = a.cross(b)
            nrm[j][i] = n.normalized() if n.length > 1e-9 else Vector((0, 0, 1))
    verts, uvs = [], []
    for layer in (0, 1):
        for j in range(ny + 1):
            for i in range(nx + 1):
                p = top[j][i] - nrm[j][i] * (thick if layer else 0)
                verts.append(tuple(p))
                uvs.append(uv_fn(i / nx, j / ny) if uv_fn else None)
    W = nx + 1
    off = (ny + 1) * W

    def vid(layer, i, j):
        return layer * off + j * W + i
    faces = []
    for j in range(ny):
        for i in range(nx):
            faces.append((vid(0, i, j), vid(0, i + 1, j), vid(0, i + 1, j + 1), vid(0, i, j + 1)))
            faces.append((vid(1, i, j + 1), vid(1, i + 1, j + 1), vid(1, i + 1, j), vid(1, i, j)))
    ring = [(i, 0) for i in range(nx)] + [(nx, j) for j in range(ny)] + [(i, ny) for i in range(nx, 0, -1)] + \
        [(0, j) for j in range(ny, 0, -1)]
    for k in range(len(ring)):
        (i0, j0), (i1, j1) = ring[k], ring[(k + 1) % len(ring)]
        faces.append((vid(0, i1, j1), vid(0, i0, j0), vid(1, i0, j0), vid(1, i1, j1)))
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    C.bc.assign(ob, BL.M[mat_key])
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    if uv_fn:
        layer = me.uv_layers.new(name="UVMap")
        for f in me.polygons:
            for li in f.loop_indices:
                vi = me.loops[li].vertex_index
                uv = uvs[vi]
                layer.data[li].uv = uv if uv is not None else (0, 0)
    else:
        C.uv(ob, BL.M[mat_key].get("repeat_m", 1))
    ob.parent = parent or R()
    C.bc.shade_smooth(ob, smooth)
    return ob


def smoothstep(e0, e1, x):
    t = max(0.0, min(1.0, (x - e0) / (e1 - e0)))
    return t * t * (3 - 2 * t)


def rr_loop(hx, hy, r, z, seg=4, cx=0.0, cy=0.0):
    """A rounded rectangle (half extents hx, hy, corner radius r) at height z, counter-clockwise from +X."""
    r = max(.002, min(r, hx - .001, hy - .001))
    pts = []
    for qx, qy, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
        ccx, ccy = qx * (hx - r), qy * (hy - r)
        for k in range(seg + 1):
            a = math.radians(a0 + 90 * k / seg)
            pts.append((cx + ccx + r * math.cos(a), cy + ccy + r * math.sin(a), z))
    return pts


def rr_loft(name, hx, hy, r, profile, mat_key, seg=4, parent=None, cx=0.0, cy=0.0, smooth=40, mats=None):
    """A rounded-rectangle solid of revolution: profile [(inset, z), ...] walks outer bottom -> rim -> inner floor; each
    point becomes a rounded rectangle inset from (hx, hy, r). Both ends are capped with a fan (a bath, a shower tray,
    a basin, a toilet cistern). mats: optional material key per profile band."""
    loops = [rr_loop(hx - i, hy - i, r - i, z, seg, cx, cy) for i, z in profile]
    n = len(loops[0])
    verts = [p for lp in loops for p in lp]
    faces, fm = [], []
    for j in range(len(loops) - 1):
        for k in range(n):
            q = (k + 1) % n
            faces.append((j * n + k, j * n + q, (j + 1) * n + q, (j + 1) * n + k))
            fm.append(j)
    c0 = len(verts)
    verts.append((cx, cy, profile[0][1]))
    c1 = len(verts)
    verts.append((cx, cy, profile[-1][1]))
    last = (len(loops) - 1) * n
    for k in range(n):
        q = (k + 1) % n
        faces.append((q, k, c0))
        fm.append(0)
        faces.append((last + k, last + q, c1))
        fm.append(len(loops) - 2)
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.update()
    ob = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(ob)
    keys = [mat_key] if not mats else sorted(set(mats), key=mats.index)
    for k in keys:
        me.materials.append(BL.M[k])
    if mats:
        for p, j in zip(me.polygons, fm):
            p.material_index = keys.index(mats[min(j, len(mats) - 1)])
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    C.uv(ob, BL.M[mat_key].get("repeat_m", 1))
    ob.parent = parent or R()
    C.bc.shade_smooth(ob, smooth)
    return ob


def drape_fn(hw, hd, ztop, hang_x, hang_front, hang_back=0.0, edge_r=.05, wrinkle=.012, seed=1, fold=None,
             fold_lift=.035, y0=None, floor=None, base_lift=.006):
    """A cloth lying on a w x d block top at `ztop` (centred on x = 0; y from -hd to +hd unless `y0`) and hanging over
    its sides (hang_x), foot (-Y, hang_front) and head (+Y, hang_back). Returns fn(s, t) for `sheet`.
    fold: ((px, py), (dx, dy)) a fold line in the flat sheet (metres, sheet-centred); the part on the far side of it
    (the side its left normal points to) is turned back over a U-bend of radius fold_lift and lies on top of the near
    side, base_lift higher (an unmade bed, a folded rug corner). Wrinkles only ever lift the cloth, so its underside
    (the sheet thickens downward) stays clear of what it lies on when ztop includes the thickness."""
    rng = random.Random(seed)
    waves = [(rng.uniform(1.5, 4.5), rng.uniform(1.5, 4.5), rng.uniform(0, 6.28), rng.uniform(.4, 1)) for _ in range(5)]
    W = 2 * hw + 2 * hang_x
    L = 2 * hd + hang_front + hang_back
    yc = 0.0 if y0 is None else y0

    def bend(e):
        # distance e past an edge -> (outward, down) around a rounded edge of radius edge_r
        if e <= 0:
            return e, 0.0
        arc = math.pi / 2 * edge_r
        if e < arc:
            a = e / edge_r
            return edge_r * math.sin(a), edge_r * (1 - math.cos(a))
        return edge_r, edge_r + (e - arc)

    def fn(s, t):
        u = (s - .5) * W
        v = -hd - hang_front + t * L
        lift = 0.0
        if fold:
            (px, py), (dx, dy) = fold
            dn = Vector((dx, dy)).normalized()
            nn = Vector((-dn.y, dn.x))
            rel = Vector((u - px, v - py))
            side = rel.dot(nn)
            if side > 0:
                r = fold_lift
                fu, fv = u - side * nn.x, v - side * nn.y
                if side < math.pi * r:
                    off, lift = r * math.sin(side / r), r * (1 - math.cos(side / r))
                else:
                    off, lift = -(side - math.pi * r), 2 * r
                u, v = fu + nn.x * off, fv + nn.y * off
                lift += base_lift * smoothstep(0, math.pi * r, side)
        ex = abs(u) - hw
        ox, dz_x = bend(ex)
        x = math.copysign(hw + ox, u) if ex > 0 else u
        if v < -hd:
            oy, dz_y = bend(-hd - v)
            y = -hd - oy
        elif v > hd:
            oy, dz_y = bend(v - hd)
            y = hd + oy
        else:
            y, dz_y = v, 0.0
        z = ztop - max(dz_x, dz_y) + lift
        if floor is not None:
            z = max(z, floor)
        w = sum(a * math.sin(fx * u + fy * v + ph) for fx, fy, ph, a in waves) / 5
        flat = 1 - smoothstep(0, .15, max(dz_x, dz_y))
        # wrinkles never push the cloth below where it rests: troughs press flat onto the surface, crests lift
        z += max(0.0, wrinkle * 1.6 * w * (.5 + .5 * flat))
        return (x, y + yc, z)
    return fn


# ============================================================================================== openable parts
def join_children(ob):
    """Join every mesh child of a moving part into it (one object, several materials); COL_ volumes and loot slots
    stay as children."""
    kids = [c for c in ob.children_recursive if c.type == "MESH" and not c.name.startswith("COL_")]
    if not kids:
        return ob
    for c in kids:
        for mod in list(c.modifiers):
            C.apply(c)
    name = ob.name
    props = {k: ob[k] for k in ob.keys()}
    bpy.ops.object.select_all(action="DESELECT")
    for c in kids:
        c.select_set(True)
    ob.select_set(True)
    bpy.context.view_layer.objects.active = ob
    bpy.ops.object.join()
    ob = bpy.context.view_layer.objects.active
    ob.name = name
    for k, v in props.items():
        ob[k] = v
    return ob


def join_openables():
    for ob in [o for o in bpy.context.scene.objects if o.name.startswith(("OPEN_DOOR", "OPEN_DRAWER", "OPEN_LID"))]:
        join_children(ob)


def hinge_door(index, x0, x1, z0, z1, yb, t, mat_key, hinge="left", ajar=12.0, style="slab", handle=None,
               glass_key=None, frame_w=.065, axis="Z", knuckles=False, col_phys=None, frame_key=None):
    """A door leaf on the -Y side of plane y = yb (its back face), hinged on its left or right edge (axis Z) or on its
    bottom edge (hinge='bottom', axis X, a drop-down oven door). style: slab | shaker | glass (a frame round a pane).
    handle: fn(door_ob, w, h, t, sx) adding the pull in the door's local frame. Returns the OPEN_DOOR object."""
    w, h = x1 - x0, z1 - z0
    if style == "slab":
        ob = bx("Door", (x0, yb - t, z0), (x1, yb, z1), mat_key, .004, col=col_phys or True)
    else:
        # recessed centre: a panel set back behind a full-thickness frame (shaker), or a glass pane (glass)
        pk = glass_key if style == "glass" else mat_key
        pt = .006 if style == "glass" else t - .007
        yb2 = yb - .002 if style == "shaker" else yb - t / 2 + pt / 2
        ob = bx("Door", (x0 + frame_w - .006, yb2 - pt, z0 + frame_w - .006), (x1 - frame_w + .006, yb2, z1 - frame_w + .006),
                pk, .002 if style == "shaker" else .0)
        co = colbox("Door", (x0, yb - t, z0), (x1, yb, z1),
                    col_phys or ("glass" if style == "glass" else BL.M[mat_key]["phys"]))
        ob["collision"] = co.name
    fy = 0.0                     # local y of the door's back face (the pivot lies on it, except for a drop-down door)
    if hinge == "bottom":
        # a drop-down door turns about its front bottom edge, so open it lies flat in front of whatever is below
        pivot = (x0, yb - t, z0)
        ob = BL.movable(ob, str(index), "OPEN_DOOR", pivot, R(), axis="X", ajar=ajar, max_deg=90, min_deg=0)
        sx = 1
        fy = t
    elif hinge == "left":
        ob = BL.movable(ob, str(index), "OPEN_DOOR", (x0, yb, z0), R(), ajar=-abs(ajar), max_deg=0, min_deg=-100)
        sx = 1
    else:
        ob = BL.movable(ob, str(index), "OPEN_DOOR", (x1, yb, z0), R(), ajar=abs(ajar), max_deg=100, min_deg=0)
        sx = -1
    ob["style"] = style
    if style in ("shaker", "glass"):
        fk = frame_key or mat_key
        # frame members in the door's local frame (hinge edge at x = 0, leaf toward sx * X, front face at y = -t)
        xa, xb = sorted((0, sx * w))
        bx("Stile", (xa, fy - t, 0), (xa + frame_w, fy, h), fk, .003, parent=ob)
        bx("Stile", (xb - frame_w, fy - t, 0), (xb, fy, h), fk, .003, parent=ob)
        bx("Rail", (xa + frame_w, fy - t, 0), (xb - frame_w, fy, frame_w), fk, .003, parent=ob)
        bx("Rail", (xa + frame_w, fy - t, h - frame_w), (xb - frame_w, fy, h), fk, .003, parent=ob)
    if handle:
        handle(ob, w, h, t - fy, sx)          # handles put themselves on the front face at local y = -(t - fy)
    if knuckles and hinge != "bottom":
        # butt hinge knuckles on the hinge edge, proud of the front face
        for zz in (.12, h - .12):
            cyl("Hinge_Knuckle", .006, .07, (0, 0, 0), "hinge", "Z", 8, parent=ob,
                mtx=Matrix.Translation((-sx * .004, -t - .002, zz)))
    return ob


def rotate_part(ob, mtx, ajar_deg=None):
    """Turn a freshly built OPEN_* part (closed, rotation 0) and everything under it by the rotation `mtx` about the
    prop origin. The part keeps an identity rotation when closed (the game resets closed parts to identity), so its
    mesh data turns, not its transform. ajar_deg then swings it about its own hinge axis."""
    rot = mtx.to_3x3().to_4x4()
    ob.location = rot @ ob.location
    ob.data.transform(rot)
    for c in ob.children_recursive:
        if c.type == "MESH":
            c.data.transform(rot)
        c.location = rot @ c.location
    if ajar_deg is not None:
        ob.rotation_euler["XYZ".index(ob.get("axis", "Z"))] = math.radians(ajar_deg)
        ob["ajar"] = ajar_deg
    return ob


def frustum(name, lo, hi, z0, z1, mat_key, col=None, bevel=0.0, parent=None):
    """A box whose bottom rectangle lo = (x0, y0, x1, y1) at z0 tapers to hi at z1 (a canopy hood, a lamp base)."""
    v = [(lo[0], lo[1], z0), (lo[2], lo[1], z0), (lo[2], lo[3], z0), (lo[0], lo[3], z0),
         (hi[0], hi[1], z1), (hi[2], hi[1], z1), (hi[2], hi[3], z1), (hi[0], hi[3], z1)]
    ob = mesh_obj(name, v, RB.BOX_FACES, mat_key, parent, bevel=bevel)
    if col:
        co = C.col_mesh(name, v, RB.BOX_FACES, col if isinstance(col, str) else RB.phys_of(mat_key))
        co.parent = parent or R()
    return ob


def drawer(index, x0, x1, z0, z1, yb, t, depth, mat_key, inner_key, ajar=.04, handle=None, style="slab",
           box_x0=None, box_x1=None, floor_z=None, frame_w=.055, slot=True):
    """A drawer: its front (slab or shaker) on the -Y side of yb, a box of sides, back and bottom behind it that runs on
    the carcass (box_x0..box_x1 = the clear opening, 1 mm runner clearance). Returns the OPEN_DRAWER object."""
    w, h = x1 - x0, z1 - z0
    if style == "shaker" and h > 2.4 * frame_w:
        fw = min(frame_w, h * .28)
        ob = bx("Drawer_Front", (x0 + fw - .006, yb - t + .007, z0 + fw - .006), (x1 - fw + .006, yb - .002, z1 - fw + .006),
                mat_key, .002)
        co = colbox("Drawer_Front", (x0, yb - t, z0), (x1, yb, z1), BL.M[mat_key]["phys"])
        ob["collision"] = co.name
    else:
        fw = 0
        ob = bx("Drawer_Front", (x0, yb - t, z0), (x1, yb, z1), mat_key, .004, col=True)
    ob = BL.movable(ob, str(index), "OPEN_DRAWER", (0, 0, 0), R(), axis="-Y", ajar=ajar, travel=depth * .8)
    if fw:
        bx("Stile", (x0, yb - t, z0), (x0 + fw, yb, z1), mat_key, .003, parent=ob)
        bx("Stile", (x1 - fw, yb - t, z0), (x1, yb, z1), mat_key, .003, parent=ob)
        bx("Rail", (x0 + fw, yb - t, z0), (x1 - fw, yb, z0 + fw), mat_key, .003, parent=ob)
        bx("Rail", (x0 + fw, yb - t, z1 - fw), (x1 - fw, yb, z1), mat_key, .003, parent=ob)
    bx0 = (box_x0 if box_x0 is not None else x0 + .02) + .001
    bx1 = (box_x1 if box_x1 is not None else x1 - .02) - .001
    side = .014
    hz = max(.05, min(h * .72, h - .045))
    zb = floor_z if floor_z is not None else z0 + .018
    ye = yb + depth
    bx("Drawer_Bottom", (bx0 + side, yb, zb), (bx1 - side, ye - side, zb + .01), inner_key, 0, parent=ob)
    for xa, xb_ in ((bx0, bx0 + side), (bx1 - side, bx1)):
        bx("Drawer_Side", (xa, yb, zb), (xb_, ye, zb + hz), inner_key, 0, parent=ob)
    bx("Drawer_Back", (bx0 + side, ye - side, zb), (bx1 - side, ye, zb + hz), inner_key, 0, parent=ob)
    if handle:
        if fw:
            # a shaker front: the pull sits on the top rail, not on the recessed panel
            handle(ob, (x0 + x1) / 2, yb - t, z1 - fw - .012, z1 + .012 - .0, w)
        else:
            handle(ob, (x0 + x1) / 2, yb - t, z0, z1, w)
    if slot is not False and slot is not None:
        BL.slot(ob, ((x0 + x1) / 2, yb + depth / 2, zb + .03), index if slot is True else slot)
    return ob


# ============================================================================================== handles
def bar_pull(parent, x, y, z, length, mat_key="handle", vertical=False, depth=.026, thick=.012, post=.010):
    """A bar pull on two stand-offs; (x, y, z) is the centre on the front face (which faces -Y)."""
    if vertical:
        bx("Handle", (x - thick / 2, y - depth - thick / 2, z - length / 2), (x + thick / 2, y - depth + thick / 2, z + length / 2),
           mat_key, thick * .3, parent=parent)
        for dz in (-length * .38, length * .38):
            bx("Handle_Post", (x - post / 2, y - depth, z + dz - post / 2), (x + post / 2, y + .001, z + dz + post / 2),
               mat_key, .001, parent=parent)
    else:
        bx("Handle", (x - length / 2, y - depth - thick / 2, z - thick / 2), (x + length / 2, y - depth + thick / 2, z + thick / 2),
           mat_key, thick * .3, parent=parent)
        for dx in (-length * .38, length * .38):
            bx("Handle_Post", (x + dx - post / 2, y - depth, z - post / 2), (x + dx + post / 2, y + .001, z + post / 2),
               mat_key, .001, parent=parent)


def knob(parent, x, y, z, r=.016, mat_key="handle"):
    cyl("Knob_Rose", r * .75, .012, (0, 0, 0), mat_key, "Y", 12, .002, parent=parent, mtx=Matrix.Translation((x, y - .005, z)))
    cyl("Knob", r, .016, (0, 0, 0), mat_key, "Y", 14, .005, parent=parent, mtx=Matrix.Translation((x, y - .019, z)))


def cup_pull(parent, x, y, z, w=.09, mat_key="handle"):
    """A cup pull: a back plate on the face, a lip standing out below it and two cheeks (open at the bottom)."""
    bx("Cup_Plate", (x - w / 2, y - .005, z - .012), (x + w / 2, y + .001, z + .022), mat_key, .002, parent=parent)
    bx("Cup_Lip", (x - w / 2, y - .03, z - .014), (x + w / 2, y - .004, z - .006), mat_key, .003, parent=parent)
    for sx in (-1, 1):
        bx("Cup_Cheek", (x + sx * w / 2 - .006 * (sx > 0), y - .03, z - .014), (x + sx * w / 2 + .006 * (sx < 0), y - .004, z + .012),
           mat_key, .002, parent=parent)


# ============================================================================================== lights
def light(index, loc, watts, rng, color=WARM, parent=None, radius=.04):
    """A KHR_lights_punctual point light at the bulb: warm, ranged, no shadows (the game spawns a Bevy PointLight)."""
    name = "LIGHT_%d" % index
    d = bpy.data.lights.new(name, "POINT")
    d.energy = watts
    d.color = color
    d.use_custom_distance = True
    d.cutoff_distance = rng
    d.use_shadow = False
    d.shadow_soft_size = radius
    d["range_m"] = rng
    d["shadows"] = False
    d["source_watts"] = watts
    ob = bpy.data.objects.new(name, d)
    bpy.context.scene.collection.objects.link(ob)
    ob.location = loc
    ob.parent = parent or R()
    return ob


# ============================================================================================== props
def begin(pid, category, set_key=None, container=None, size="medium", mount=None, mount_z=None, design=""):
    r = RB.begin(pid, category, container, size)
    for k in ("rebuilt",):
        if k in r.keys():
            del r[k]
    r["pivot"] = {"wall": "back face, lowest point", "ceiling": "ceiling mount point (hangs below)"}.get(mount, "ground centre")
    r["furniture_set"] = set_key or "shared"
    r["design"] = design
    if mount:
        r["mount"] = mount
    if mount_z is not None:
        r["mount_z_m"] = mount_z
    common_mats()
    return r


def common_mats():
    mat("handle", "BrushedSteel", "sheet_metal", detail="brushed_metal.png", albedo=(.55, .55, .56), rough=.35, metal=.85)
    mat("hinge", "HingeSteel", "sheet_metal", albedo=(.45, .45, .46), rough=.4, metal=.8)
    mat("inner", "CabinetInside", "wood_thin", "picket_wood_white", (.30, .26, .20), rough=.8)
    mat("dark", "DarkPlastic", "plastic", albedo=(.025, .028, .03), rough=.6)
    mat("chrome", "Chrome", "sheet_metal", albedo=(.62, .62, .63), rough=.18, metal=1.0)
    mat("stain", "Stain", "plastic", albedo=(.075, .045, .022), rough=.3)
    mat("ceramic", "Ceramic", "plastic", "truck_paint_white", (.74, .72, .68), rough=.25)
    mat("paper", "Paper", "fabric", albedo=(.72, .70, .64), rough=.9)
    mat("glass", "Glass", "glass", albedo=(.43, .57, .55), rough=.12, alpha=.28)
    mat("tin", "TinLabel", "sheet_metal", "fibercement_panel", (.46, .20, .09), .5)
    mat("tin2", "TinLabelCream", "sheet_metal", "fibercement_panel", (.55, .50, .38), .5)
    mat("pan", "PanSteel", "sheet_metal", detail="brushed_metal.png", albedo=(.45, .45, .46), rough=.35, metal=.85)
    mat("book_a", "BookSage", "wood_thin", "fibercement_panel", (.20, .26, .18), .7)
    mat("book_b", "BookClay", "wood_thin", "fibercement_panel", (.45, .17, .08), .7)
    mat("book_c", "BookCream", "wood_thin", "fibercement_panel", (.58, .54, .44), .7)
    mat("book_d", "BookNavy", "wood_thin", "fibercement_panel", (.05, .08, .13), .7)


def stain(name, x, y, z, r, seed=3, parent=None):
    """A flat irregular spill 1.5 mm proud of a surface (a coffee ring, a dried puddle)."""
    rng = random.Random(seed)
    n = 14
    pts = []
    for k in range(n):
        a = 2 * math.pi * k / n
        rr = r * rng.uniform(.65, 1.15)
        pts.append((x + rr * math.cos(a), y + rr * .8 * math.sin(a)))
    return prism(name, pts, "Z", z, z + .0015, "stain", 0, parent=parent)


def finish(pid, category, container=None, extra=None, source=None):
    join_openables()
    RB.merge_static()
    src = source or ("original procedural, furniture sets 2026-10-11 (assets/props/furniture_sets/build_furniture_sets.py)")
    entry = RB.save(pid, category, src, container)
    r = R()
    entry["furniture_set"] = r.get("furniture_set", "shared")
    for k in ("mount", "mount_z_m", "design"):
        if k in r.keys() and r[k] != "":
            entry[k] = r[k]
    lights = []
    for ob in bpy.context.scene.objects:
        if ob.type == "LIGHT":
            p = ob.matrix_world.translation
            lights.append(dict(name=ob.name, type="point", position=[round(v, 4) for v in p], source_watts=ob.data.energy,
                               color=[round(c, 3) for c in ob.data.color], range_m=ob.data.cutoff_distance, shadows=False,
                               export="KHR_lights_punctual"))
    if lights:
        entry["lights"] = lights
    if extra:
        entry.update(extra)
    entry = C.plain(entry)
    BL.CATALOG[-1] = entry
    dest = BL.PROPS / category / pid
    C.write(dest / "metadata.json", entry)
    return entry
