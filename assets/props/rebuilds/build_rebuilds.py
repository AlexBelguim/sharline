"""Library props rebuilt on 2026-10-11 from the prop audit's open REBUILD list (art/props_audit/REPORT.md).

  blender -b --factory-startup -P assets/props/rebuilds/build_rebuilds.py [-- --only id,id]

These ids used to be the old Showhome's procedural props (assets/maps/showhome/build_props.py, imported by
assets/maps/showhome_v3/import_legacy_props.py): solid painted blocks that filled the old map's collision brushes.
They are rebuilt here as real v3 library props, with the v3 kit's look (bevelled parts, the painted v2 textures, the
sage / clay / cream palette) and DIRECTION_LOG 19 (the world is abandoned: doors left open, a lid propped up, a
missing picket, parcels on the floor; stylized, not photoreal grime). The old builders stay untouched because the old
Showhome map still draws them.

Same ids and catalog fields. Every prop: front at -Y, pivot at the base centre on Z = 0, metres, its own COL_ volumes
(convex, with phys), glb + lod1 + collision.json + metadata.json through build_library.save_prop, and the catalog
entry merged in place by id. Static parts of one material are joined into one mesh per material (fewer draw calls);
openable parts stay separate.

- buildings: parcel_hub, shed_clay, shed_sage
- furniture: kitchen_island, workbench, garage_shelving, model_table, armchair_boxed
- containers: chest_of_drawers (lootable like the dresser: four real drawers, each OPEN_DRAWER_n ajar 3-5 cm with its
  LOOT_SLOT_n; moved from furniture to containers so build mode closes it when it is decor)
- utilities: bin_store, rain_tank, shuttle_stop
- fences: picket_fence_1m, picket_fence_2m, picket_run_5m, picket_run_10m (open, thin picket fences in the style of
  picket_panel, now along X like it)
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
sys.path.insert(0, str(ROOT / "assets/maps/showhome_v3"))
import common as C  # noqa: E402
import build_library as BL  # noqa: E402

R = None          # the current prop root
PID = None
BOX_FACES = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]


# ============================================================================================== helpers
def addmat(key, name, phys, tex=None, tint=(1, 1, 1), rough=.75, metal=0, alpha=1):
    BL.M[key] = C.material(name, phys, tex, tint, rough, metal, alpha)
    return BL.M[key]


def phys_of(mat):
    return BL.M[mat]["phys"]


def colbox(name, lo, hi, phys, parent=None, walkable=True, kind="solid"):
    lo, hi = [min(a, b) for a, b in zip(lo, hi)], [max(a, b) for a, b in zip(lo, hi)]
    co = C.col_box(name, tuple(lo), tuple(hi), phys, kind=kind, walkable=walkable)
    co.parent = parent or R
    return co


def box(name, lo, hi, mat, bevel=.006, col=None, parent=None):
    """Axis box from two corners. col: None | True (the material's phys) | a phys id."""
    lo, hi = Vector([min(a, b) for a, b in zip(lo, hi)]), Vector([max(a, b) for a, b in zip(lo, hi)])
    ob = C.box(name, tuple(hi - lo), tuple((lo + hi) / 2), BL.M[mat], bevel, parent or R, False, local=True)
    if col:
        co = colbox(name, lo, hi, col if isinstance(col, str) else phys_of(mat), parent)
        ob["collision"] = co.name
    return ob


def box_corners(size, mtx):
    sx, sy, sz = (s / 2 for s in size)
    pts = [(-sx, -sy, -sz), (sx, -sy, -sz), (sx, sy, -sz), (-sx, sy, -sz),
           (-sx, -sy, sz), (sx, -sy, sz), (sx, sy, sz), (-sx, sy, sz)]
    return [tuple(mtx @ Vector(p)) for p in pts]


def obox(name, size, mtx, mat, bevel=.006, col=None, parent=None):
    """A box of `size` centred at the origin, then moved by the 4x4 `mtx` (rotated parts)."""
    ob = C.box(name, tuple(size), (0, 0, 0), BL.M[mat], bevel, parent or R, False, local=True)
    ob.data.transform(mtx)
    if col:
        co = C.col_mesh(name, box_corners(size, mtx), BOX_FACES, col if isinstance(col, str) else phys_of(mat))
        co.parent = parent or R
        ob["collision"] = co.name
    return ob


def at(loc, rz=0.0, rx=0.0, ry=0.0):
    return (Matrix.Translation(Vector(loc)) @ Matrix.Rotation(math.radians(rz), 4, "Z")
            @ Matrix.Rotation(math.radians(ry), 4, "Y") @ Matrix.Rotation(math.radians(rx), 4, "X"))


def finish_mesh(ob, bevel=0.0, smooth=35):
    bm = bmesh.new()
    bm.from_mesh(ob.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(ob.data)
    bm.free()
    if bevel:
        C.bc.add_bevel(ob, bevel, 1)
    C.apply(ob)
    C.bc.shade_smooth(ob, smooth)
    return ob


def uv_rep(ob, mat):
    rep = BL.M[mat].get("repeat_m", 1)
    if rep != 1:
        for loop in ob.data.uv_layers[0].data:
            loop.uv /= rep
    return ob


def prism(name, pts, axis, a0, a1, mat, bevel=0.0, col=None, parent=None, mtx=None):
    """Extrude the polygon `pts` (2D, in the plane across `axis`) from a0 to a1 along the axis. axis 'Y': pts are
    (x, z); 'X': (y, z); 'Z': (x, y)."""
    def p3(u, v, a):
        return {"Y": (u, a, v), "X": (a, u, v), "Z": (u, v, a)}[axis]
    n = len(pts)
    verts = [p3(u, v, a0) for u, v in pts] + [p3(u, v, a1) for u, v in pts]
    if mtx is not None:
        verts = [tuple(mtx @ Vector(v)) for v in verts]
    faces = [tuple(reversed(range(n))), tuple(range(n, 2 * n))] + [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]
    ob = C.mesh(name, verts, faces, BL.M[mat], None)
    ob.parent = parent or R
    if BL.M[mat].get("repeat_m", 1) != 1:
        for loop in ob.data.uv_layers[0].data:
            loop.uv /= BL.M[mat]["repeat_m"]
    finish_mesh(ob, bevel)
    if col:
        co = C.col_mesh(name, verts, faces, col if isinstance(col, str) else phys_of(mat))
        co.parent = parent or R
        ob["collision"] = co.name
    return ob


def cyl(name, r, depth, loc, mat, axis="Z", verts=16, bevel=0.0, r2=None, parent=None, mtx=None):
    rot = {"X": (0, 90, 0), "Y": (90, 0, 0), "Z": (0, 0, 0)}[axis]
    ob = C.bc.cylinder(name, r, depth, loc=loc, rot=rot, verts=verts, mat=BL.M[mat], bevel=bevel, segments=1,
                       smooth=40, radius2=r2)
    C.apply(ob)
    if mtx is not None:
        ob.data.transform(mtx)
    ob.parent = parent or R
    return ob


def lathe(name, profile, mat, segs=24, parent=None, centre=(0, 0)):
    """Revolve [(r, z), ...] around the Z axis through `centre`. r = 0 makes a pole (triangle fan)."""
    cx, cy = centre
    verts, rings = [], []
    for r, z in profile:
        if r <= 1e-6:
            rings.append([len(verts)])
            verts.append((cx, cy, z))
        else:
            ring = []
            for k in range(segs):
                a = 2 * math.pi * k / segs
                ring.append(len(verts))
                verts.append((cx + r * math.cos(a), cy + r * math.sin(a), z))
            rings.append(ring)
    faces = []
    for a, b in zip(rings, rings[1:]):
        if len(a) == 1 and len(b) == 1:
            continue
        for k in range(segs):
            q = (k + 1) % segs
            if len(a) == 1:
                faces.append((a[0], b[q], b[k]))
            elif len(b) == 1:
                faces.append((a[k], a[q], b[0]))
            else:
                faces.append((a[k], a[q], b[q], b[k]))
    ob = C.mesh(name, verts, faces, BL.M[mat], None)
    ob.parent = parent or R
    finish_mesh(ob, 0, smooth=50)
    return ob


def ngon_prism_col(name, cx, cy, r, z0, z1, phys, n=16):
    pts = [(cx + r * math.cos(2 * math.pi * k / n), cy + r * math.sin(2 * math.pi * k / n)) for k in range(n)]
    verts = [(x, y, z0) for x, y in pts] + [(x, y, z1) for x, y in pts]
    faces = [tuple(reversed(range(n))), tuple(range(n, 2 * n))] + [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]
    co = C.col_mesh(name, verts, faces, phys)
    co.parent = R
    return co


def carton(name, lo, hi, rz=0.0, tape=True, open_flaps=False, col=True):
    """A moving carton with tape across the top (or two flaps folded up)."""
    lo, hi = Vector(lo), Vector(hi)
    c = (lo + hi) / 2
    size = hi - lo
    m = at((c.x, c.y, c.z), rz)
    obox(name, size, m, "cardboard", .006, "wood_thin" if col else None)
    if tape and not open_flaps:
        obox(name + "_Tape", (size.x * .22, size.y + .004, .004), m @ Matrix.Translation((0, 0, size.z / 2 + .001)),
             "tape", .0)
    if open_flaps:
        for s in (-1, 1):
            f = m @ Matrix.Translation((0, s * size.y / 2, size.z / 2)) @ Matrix.Rotation(math.radians(90 - s * 25), 4, "X") \
                @ Matrix.Translation((0, size.y * .22, .003))
            obox(name + "_Flap", (size.x - .01, size.y * .44, .006), f, "cardboard", .002)


def ground(ob):
    """Shift a mesh (child of the root) so its lowest point is on Z = 0."""
    zmin = min(v.co.z for v in ob.data.vertices)
    ob.data.transform(Matrix.Translation((0, 0, -zmin)))
    return ob


def frustum_col(name, cx, cy, r0, z0, r1, z1, phys, n=16):
    pts = [(math.cos(2 * math.pi * k / n), math.sin(2 * math.pi * k / n)) for k in range(n)]
    verts = [(cx + r0 * u, cy + r0 * v, z0) for u, v in pts] + [(cx + r1 * u, cy + r1 * v, z1) for u, v in pts]
    faces = [tuple(reversed(range(n))), tuple(range(n, 2 * n))] + [(k, (k + 1) % n, n + (k + 1) % n, n + k) for k in range(n)]
    co = C.col_mesh(name, verts, faces, phys)
    co.parent = R
    return co


def merge_static(keep=()):
    """Join the static root children of each material into one mesh."""
    groups = {}
    for ob in list(R.children):
        if ob.type != "MESH" or ob.name.startswith(("COL_", "OPEN_")) or ob.children or ob.name in keep:
            continue
        if len(ob.data.materials) != 1:
            continue
        groups.setdefault(ob.data.materials[0].name, []).append(ob)
    for key, obs in groups.items():
        if len(obs) > 1:
            bpy.ops.object.select_all(action="DESELECT")
            for o in obs:
                o.select_set(True)
            bpy.context.view_layer.objects.active = obs[0]
            bpy.ops.object.join()
        j = obs[0]
        j.name = PID + "_" + key.replace("M_V3_", "")
        j.data.name = j.name
        if "collision" in j.keys():
            del j["collision"]


def begin(pid, category, container=None, size="medium"):
    global R, PID
    PID = pid
    R = BL.begin(pid, category, container, size)
    R["pivot"] = "ground centre"
    R["rebuilt"] = "2026-10-11 prop rebuild (art/props_audit REBUILD list), assets/props/rebuilds/build_rebuilds.py"
    addmat("cardboard", "Cardboard", "wood_thin", "cardboard")
    addmat("tape", "PackingTape", "plastic", None, (.55, .45, .28), rough=.45)
    addmat("graphite", "Graphite", "sheet_metal", None, (.035, .038, .045), rough=.55)
    addmat("lining", "DarkLining", "wood_thin", None, (.05, .045, .04), rough=.9)
    return R


def save(pid, category, source, container=None):
    entry_before = len(BL.CATALOG)
    BL.save_prop(R, pid, category, source, container=container)
    assert len(BL.CATALOG) == entry_before + 1
    return BL.CATALOG[-1]


# ============================================================================================== fences
PK_W, PK_Y0, PK_Y1 = .065, -.035, -.015       # picket width, back/front faces (in front of the rails)


def picket(name, x, mat="cream", tilt=0.0, z0=.105, z1=1.165, pivot_z=.80):
    """Pointed (dog-ear) picket, 65 x 20 mm, nailed to the front of the rails."""
    w = PK_W / 2
    pts = [(x - w, z0), (x + w, z0), (x + w, z1 - .042), (x, z1), (x - w, z1 - .042)]
    mtx = None
    if tilt:
        # A picket hanging from its top nail: turned about the nail (on the picket's axis) in the fence plane.
        mtx = Matrix.Translation((x, 0, pivot_z)) @ Matrix.Rotation(math.radians(tilt), 4, "Y") @ \
            Matrix.Translation((-x, 0, -pivot_z))
    return prism(name, pts, "Y", PK_Y0, PK_Y1, mat, .004, col="wood_thin", mtx=mtx)


def post(name, x, size=.07, h=1.2, cap=True):
    s = size / 2
    box(name, (x - s, -s, 0), (x + s, s, h), "cream", .006, col="wood_thick")
    if cap:
        box(name + "_Cap", (x - s - .008, -s - .008, h), (x + s + .008, s + .008, h + .028), "cream", .006)


def fence_bay(x0, x1, index, missing=(), tilted=None):
    """Rails and pickets between two post faces (x0 < x1)."""
    for z in (.25, .80):
        box("Rail", (x0, -.015, z - .0325), (x1, .015, z + .0325), "cream", .005, col="wood_thin")
    span = x1 - x0
    n = max(2, round((span - .006) / .128))
    pitch = (span - .006 - PK_W) / (n - 1)
    for k in range(n):
        if (index, k) in missing:
            continue
        x = x0 + .003 + PK_W / 2 + k * pitch
        picket("Picket", x, tilt=tilted[2] if tilted and (index, k) == tilted[:2] else 0.0)


def picket_fence(length, posts, gate_end=None, missing=(), tilted=None):
    """An open picket fence along X, `length` overall (posts included), front at -Y. posts: post centre xs."""
    for i, x in enumerate(posts):
        gate = gate_end is not None and i == gate_end
        post("Gate_Post" if gate else "Post", x, .10 if gate else .07, 1.26 if gate else 1.2)
    for i, (a, b) in enumerate(zip(posts, posts[1:])):
        ha = (.10 if gate_end == i else .07) / 2
        hb = (.10 if gate_end == i + 1 else .07) / 2
        fence_bay(a + ha, b - hb, i, missing, tilted)
    R["fence"] = "open picket fence (pointed pickets on two rails), %.2f m along X; picket_panel style" % length


def build_fence(pid):
    if pid == "picket_fence_1m":
        picket_fence(1.0, [-.465, .465])
    elif pid == "picket_fence_2m":
        picket_fence(2.0, [-.965, .965])
    elif pid == "picket_run_5m":
        picket_fence(5.0, [-2.45, 0, 2.465], gate_end=0, missing={(1, 6)})
    elif pid == "picket_run_10m":
        xs = [-5.265 + k * (10.515 / 5) for k in range(6)]
        xs[-1] = 5.25
        picket_fence(10.6, xs, gate_end=5, missing={(1, 4), (3, 9)}, tilted=(3, 10, 5.0))


# ============================================================================================== sheds
def shed_building(wall_key, door_key="cream"):
    """The v3 `shed` design (build_library.shed), larger: walls between corner trims, two seated roof slabs under a
    ridge cap, closed gables, an inset door on an inner-face hinge (left open), plus a side window and a shelf."""
    w, d, h = 3.4, 3.2, 2.25
    t, rise, over, thk = .06, .52, .12, .065
    hw, hd = w / 2, d / 2
    # walls: sides full depth, back and front between them
    wy0, wy1, wz0, wz1 = -.55, .55, 1.05, 1.72            # window in the -X wall
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - t)))
        if sx < 0:
            box("Shed_Side", (xa, -hd, 0), (xb, wy0, h), wall_key, .004, col=True)
            box("Shed_Side", (xa, wy1, 0), (xb, hd, h), wall_key, .004, col=True)
            box("Shed_Side", (xa, wy0, 0), (xb, wy1, wz0), wall_key, .004, col=True)
            box("Shed_Side", (xa, wy0, wz1), (xb, wy1, h), wall_key, .004, col=True)
        else:
            box("Shed_Side", (xa, -hd, 0), (xb, hd, h), wall_key, .004, col=True)
    box("Shed_Back", (-hw + t, hd - t, 0), (hw - t, hd, h), wall_key, .004, col=True)
    dw = .55
    for sx in (-1, 1):
        xa, xb = sorted((sx * dw, sx * (hw - t)))
        box("Shed_Front", (xa, -hd, 0), (xb, -hd + t, h), wall_key, .004, col=True)
    box("Shed_Lintel", (-dw, -hd, h - .20), (dw, -hd + t, h), wall_key, .004, col=True)
    box("Shed_Floor", (-hw + t, -hd + t, 0), (hw - t, hd - t, .05), "wood", .004, col=True)
    box("Shed_Threshold", (-dw - .07, -hd - .03, 0), (dw + .07, -hd + t, .05), "post", .004, col=True)
    # cream corner trims and door casing (18 mm proud)
    for sx in (-1, 1):
        for sy in (-1, 1):
            xa, xb = sorted((sx * (hw + .018), sx * (hw - .09)))
            ya, yb = sorted((sy * (hd + .018), sy * hd))
            box("Corner_Trim", (xa, ya, 0), (xb, yb, h - .03), "cream", .004)
            xa, xb = sorted((sx * (hw + .018), sx * hw))
            ya, yb = sorted((sy * hd, sy * (hd - .09)))
            box("Corner_Trim", (xa, ya, 0), (xb, yb, h - .03), "cream", .004)
    for sx in (-1, 1):
        xa, xb = sorted((sx * dw, sx * (dw + .07)))
        box("Door_Casing", (xa, -hd - .018, 0), (xb, -hd, h - .20), "cream", .004)
    box("Door_Casing", (-dw - .07, -hd - .018, h - .20), (dw + .07, -hd, h - .13), "cream", .004)
    # front cover battens at the panel joints
    for x in (-1.25, -.85, .85, 1.25):
        box("Batten", (x - .02, -hd - .012, .02), (x + .02, -hd, h - .04), "cream", .003)
    # side window: glass in the wall, a cream frame and sill outside
    gx = -hw + .006
    box("Window_Glass", (gx - .006, wy0, wz0), (gx + .006, wy1, wz1), "glass", .001, col="glass")
    xo = -hw - .02
    box("Window_Frame", (xo, wy0 - .06, wz1), (-hw, wy1 + .06, wz1 + .06), "cream", .004)
    box("Window_Frame", (xo - .02, wy0 - .08, wz0 - .05), (-hw, wy1 + .08, wz0), "cream", .004)
    for y in (wy0 - .06, wy1):
        box("Window_Frame", (xo, y, wz0), (-hw, y + .06, wz1), "cream", .004)
    box("Window_Mullion", (-hw - .02, -.02, wz0), (gx + .006, .02, wz1), "cream", .003)
    # roof: two slabs seated on the walls, a ridge cap, closed gables
    xe = hw + over
    for sx in (-1, 1):
        top = [(0, -hd - .14, h + rise), (sx * xe, -hd - .14, h), (sx * xe, hd + .14, h), (0, hd + .14, h + rise)]
        verts = top + [(x, y, z - thk) for x, y, z in top]
        rob, _ = BL.prism_mesh("Shed_Roof", verts, "roof_lichen", R)
        uv_rep(rob, "roof_lichen")
        co = C.col_mesh("Shed_Roof", verts, [(0, 1, 2, 3), (4, 7, 6, 5), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3),
                                             (3, 7, 4, 0)], "cladding")
        co.parent = R
        # fascia board under the eave
        box("Fascia", (sx * (xe - .025) - .0125, -hd - .14, h - thk - .09), (sx * (xe - .025) + .0125, hd + .14,
                                                                              h - thk + .006), "cream", .004)
    box("Shed_RidgeCap", (-.10, -hd - .16, h + rise - .02), (.10, hd + .16, h + rise + .035), "post", .006)
    apex = h + rise - thk + .007
    for y0, y1 in ((-hd, -hd + t), (hd - t, hd)):
        g = [(-hw, y0, h), (hw, y0, h), (0, y0, apex)]
        gv = g + [(x, y1, z) for x, _, z in g]
        gf = [(0, 1, 2), (3, 5, 4), (0, 3, 4, 1), (1, 4, 5, 2), (2, 5, 3, 0)]
        gob = C.mesh("Shed_Gable", gv, gf, BL.M[wall_key], None)
        gob.parent = R
        uv_rep(gob, wall_key)
        finish_mesh(gob)
        co = C.col_mesh("Shed_Gable", gv, gf, "wood_thin")
        co.parent = R
    # gable vent (cream louvre) on the front
    box("Gable_Vent", (-.18, -hd - .015, h + .14), (.18, -hd, h + .30), "cream", .004)
    for k in range(3):
        box("Vent_Slat", (-.15, -hd - .03, h + .16 + k * .05), (.15, -hd - .015, h + .18 + k * .05), "graphite", .002)
    # the door: inset leaf hinged on its inner face, left open (structural door, like `shed`)
    lt = .035
    yi = -hd + t - .012
    leaf = BL.add("Shed_Door", (1.04, lt, 1.94), (0, yi - lt / 2, .052 + .97), door_key, R)
    leaf = BL.movable(leaf, "Shed", "OPEN_DOOR", (-.52, yi, .052), R, ajar=100, max_deg=110)
    leaf["ajar"] = 12
    leaf["pose"] = "open"
    BL.pull(leaf, (.95, -lt, .92), .14, vertical=True)
    for z in (.25, 1.70):
        BL.add("Door_Hinge", (.04, .02, .06), (-.012, -lt / 2, z), "steel", leaf, .003, False)
    for z in (.35, 1.0, 1.6):
        BL.add("Door_Ledge", (.98, .016, .10), (.52, -lt - .008, z), door_key, leaf, .003, False)
    # inside: a shelf on the back wall with two cartons, a carton and a tipped bucket on the floor
    box("Shelf", (-1.1, hd - t - .34, 1.18), (1.1, hd - t, 1.21), "wood", .004, col="wood_thin")
    for x in (-.9, .9):
        box("Shelf_Bracket", (x - .02, hd - t - .30, 1.0), (x + .02, hd - t, 1.18), "steel", .003)
    carton("Carton", (-.95, hd - t - .32, 1.21), (-.55, hd - t - .04, 1.45), 4)
    carton("Carton", (.2, hd - t - .30, 1.21), (.52, hd - t - .06, 1.40), -6)
    carton("Carton", (.55, .55, .05), (1.05, 1.0, .40), 12, open_flaps=True)
    cyl("Bucket", .12, .30, (0, 0, 0), "redsteel", "Z", 16, .004, r2=.14, mtx=at((-.9, .9, .19), 30, 0, 82))


def build_shed(pid):
    clay = pid == "shed_clay"
    addmat("roof_lichen", "RoofLichen", "cladding", "roof_shingle_dark_lichen")
    if clay:
        addmat("walls", "ShedClayBoards", "wood_thin", "fibercement_clay_weathered")
        door = "sage"
    else:
        addmat("walls", "ShedSageBoards", "wood_thin", "fibercement_sage_weathered")
        door = "clay"
    shed_building("walls", door)
    R["design"] = "v3 shed design in %s: 3.4 x 3.2 m, door left open, side window" % ("clay" if clay else "sage")


# ============================================================================================== parcel hub
def build_parcel_hub():
    """A walk-in printed-concrete parcel kiosk: door left open and a service hatch with a half-raised shutter on
    the -Y front under a canopy, a locker wall on the +X side (a few lockers hanging open), parcels inside."""
    addmat("printed", "PrintedDusty", "concrete", "printed_concrete_layers_dusty")
    addmat("shutter", "ShutterSteel", "sheet_metal", "metal_corrugated_site", (.75, .76, .74))
    addmat("locker", "LockerSage", "sheet_metal", "fibercement_panel", (.30, .38, .27), rough=.6)
    W, D, H, t = 4.0, 5.0, 2.9, .2
    hw, hd = W / 2, D / 2
    # walls (printed concrete), front with a door and a hatch opening
    box("Wall_Back", (-hw, hd - t, 0), (hw, hd, H), "printed", .01, col=True)
    box("Wall_Side_X+", (hw - t, -hd + t, 0), (hw, hd - t, H), "printed", .01, col=True)
    sw = [(-hd + t, -.45), (.45, hd - t)]
    for y0, y1 in sw:
        box("Wall_Side_X-", (-hw, y0, 0), (-hw + t, y1, H), "printed", .01, col=True)
    box("Wall_Side_X-", (-hw, -.45, 0), (-hw + t, .45, 1.6), "printed", .01, col=True)
    box("Wall_Side_X-", (-hw, -.45, 2.2), (-hw + t, .45, H), "printed", .01, col=True)
    dx0, dx1, dh = -1.55, -.6, 2.1
    hx0, hx1, hz0, hz1 = .15, 1.5, .95, 1.9
    fy0, fy1 = -hd, -hd + t
    box("Wall_Front", (-hw, fy0, 0), (dx0, fy1, H), "printed", .01, col=True)
    box("Wall_Front", (dx1, fy0, 0), (hx0, fy1, H), "printed", .01, col=True)
    box("Wall_Front", (hx1, fy0, 0), (hw, fy1, H), "printed", .01, col=True)
    box("Wall_Front", (dx0, fy0, dh), (dx1, fy1, H), "printed", .01, col=True)
    box("Wall_Front", (hx0, fy0, 0), (hx1, fy1, hz0), "printed", .01, col=True)
    box("Wall_Front", (hx0, fy0, hz1), (hx1, fy1, H), "printed", .01, col=True)
    # slot window on the -X side
    box("Side_Glass", (-hw + .09, -.45, 1.6), (-hw + .11, .45, 2.2), "glass", .001, col="glass")
    # floor, roof slab, coping band and membrane
    box("Floor", (-hw + t, -hd + t, 0), (hw - t, hd - t, .06), "concrete", .004, col=True)
    box("Roof_Slab", (-hw, -hd, H), (hw, hd, H + .12), "concrete", .01, col=True)
    for sx in (-1, 1):
        box("Coping", (sx * (hw + .03) - (.15 if sx > 0 else 0) + (0 if sx > 0 else 0), -hd - .03, H + .12),
            (sx * (hw + .03) + (0 if sx > 0 else .15), hd + .03, H + .27), "cream", .008)
    box("Coping", (-hw + .12, -hd - .03, H + .12), (hw - .12, -hd + .12, H + .27), "cream", .008)
    box("Coping", (-hw + .12, hd - .12, H + .12), (hw - .12, hd + .03, H + .27), "cream", .008)
    box("Roof_Membrane", (-hw + .12, -hd + .12, H + .12), (hw - .12, hd - .12, H + .14), "flat_roof", .004)
    box("Roof_Unit", (.4, 1.2, H + .14), (1.3, 2.0, H + .62), "cream", .02, col="sheet_metal")
    box("Roof_Unit_Grille", (.55, 1.19, H + .26), (1.15, 1.2, H + .52), "graphite", .002)
    # door casing (sage steel) and a door leaf left open outward (structural)
    for x in (dx0 - .06, dx1):
        box("Door_Frame", (x, fy0 - .02, 0), (x + .06, fy0, dh + .06), "locker", .004)
    box("Door_Frame", (dx0 - .06, fy0 - .02, dh), (dx1 + .06, fy0, dh + .06), "locker", .004)
    lw = dx1 - dx0 + .08
    leaf = BL.add("Hub_Door", (lw, .045, dh + .02), (dx0 - .04 + lw / 2, fy0 - .022 - .0225, .01 + (dh + .02) / 2),
                  "locker", R)
    leaf = BL.movable(leaf, "Hub", "OPEN_DOOR", (dx0 - .04, fy0 - .022, 0), R, ajar=-75, max_deg=0, min_deg=-90)
    leaf["ajar"] = -12
    leaf["pose"] = "open"
    BL.pull(leaf, (lw - .07, -.045, 1.0), .16, vertical=True)
    BL.add("Door_Vision_Glass", (.14, .05, .5), (lw / 2, -.0225, 1.45), "glass", leaf, .002, False)
    for z in (.3, 1.8):
        BL.add("Door_Hinge", (.03, .02, .07), (-.01, -.0225, z), "steel", leaf, .003, False)
    # service hatch: a counter shelf outside, a shutter half down, a counter inside
    box("Hatch_Counter", (hx0 - .05, fy0 - .30, hz0 - .05), (hx1 + .05, fy1 + .35, hz0), "cream", .008, col="wood_thick")
    for x in (hx0 + .1, hx1 - .1):
        box("Counter_Bracket", (x - .015, fy0 - .26, hz0 - .3), (x + .015, fy0, hz0 - .05), "graphite", .003)
    box("Shutter_Box", (hx0 - .06, fy0 - .16, hz1), (hx1 + .06, fy0, hz1 + .2), "shutter", .01)
    box("Shutter", (hx0 - .02, fy0 - .07, 1.42), (hx1 + .02, fy0 - .04, hz1), "shutter", .004, col="sheet_metal")
    box("Shutter_Bar", (hx0 - .02, fy0 - .09, 1.38), (hx1 + .02, fy0 - .03, 1.42), "graphite", .004)
    for x in (hx0 - .04, hx1):
        box("Shutter_Guide", (x, fy0 - .08, hz0), (x + .04, fy0, hz1), "graphite", .004)
    box("Inner_Counter", (hx0 - .2, fy1, 0), (hx1 + .2, fy1 + .55, hz0 - .05), "cream", .008, col="wood_thick")
    # canopy over the front on two posts
    cy0 = -hd - 1.35
    box("Canopy", (-hw - .2, cy0, 2.62), (hw + .2, -hd, 2.74), "graphite", .01, col="sheet_metal")
    box("Canopy_Fascia", (-hw - .2, cy0 - .02, 2.58), (hw + .2, cy0 + .06, 2.78), "locker", .006)
    for x in (-hw - .05, hw + .05):
        box("Canopy_Post", (x - .05, cy0 + .1, 0), (x + .05, cy0 + .2, 2.62), "graphite", .006, col="metal_heavy")
    box("Canopy_Light", (-.6, cy0 + .4, 2.59), (.6, cy0 + .55, 2.62), "cream", .004)
    # locker wall on the +X side: a cream carcass, sage doors, three lockers left open (dark cells behind)
    lx0, lx1 = hw, hw + .45
    ly0, ly1, lz0, lz1 = -1.95, 1.95, .1, 2.25
    cols, rows = 6, 5
    cw, ch = (ly1 - ly0) / cols, (lz1 - lz0) / rows
    box("Locker_Plinth", (lx0, ly0, 0), (lx1 - .03, ly1, lz0), "graphite", .004)
    box("Locker_Back", (lx0, ly0, lz0), (lx0 + .04, ly1, lz1), "lining", .002)
    box("Locker_Top", (lx0, ly0 - .03, lz1 - .012), (lx1 + .02, ly1 + .03, lz1 + .06), "cream", .006)
    for k in range(cols + 1):
        y = ly0 + k * cw
        box("Locker_Divider", (lx0 + .04, y - .012, lz0), (lx1, y + .012, lz1), "cream", .002)
    for k in range(rows):
        z = lz0 + k * ch
        box("Locker_Shelf", (lx0 + .04, ly0, z - .012), (lx1, ly1, z + .012), "cream", .002)
    colbox("Lockers", (lx0, ly0 - .03, 0), (lx1 + .02, ly1 + .03, lz1 + .06), "sheet_metal")
    open_cells = {(1, 3): 105, (4, 1): 70, (5, 4): 95}
    for c in range(cols):
        for r in range(rows):
            y0, y1 = ly0 + c * cw + .015, ly0 + (c + 1) * cw - .015
            z0, z1 = lz0 + r * ch + .015, lz0 + (r + 1) * ch - .015
            if (c, r) in open_cells:
                # door hung on its -Y edge, swung open about Z
                ang = open_cells[(c, r)]
                m = Matrix.Translation((lx1 + .003, y0, (z0 + z1) / 2)) @ Matrix.Rotation(math.radians(-ang), 4, "Z") @ \
                    Matrix.Translation((.009, (y1 - y0) / 2, 0))
                obox("Locker_Door_Open", (.018, y1 - y0, z1 - z0), m, "locker", .004, "sheet_metal")
                if (c, r) == (1, 3):
                    carton("Locker_Parcel", (lx0 + .08, y0 + .05, z0), (lx0 + .36, y1 - .06, z0 + .16), 3, col=False)
                continue
            box("Locker_Door", (lx1 - .002, y0, z0), (lx1 + .016, y1, z1), "locker", .004)
            box("Locker_Handle", (lx1 + .016, y1 - .08, (z0 + z1) / 2 - .05), (lx1 + .03, y1 - .05, (z0 + z1) / 2 + .05),
                "graphite", .003)
    # inside: parcels left on the floor and the counter
    parcels = [((-1.2, 1.6), (.5, .42, .38), 8), ((-.62, 1.78), (.36, .3, .26), -14), ((-1.0, 1.0), (.46, .36, .30), 22),
               ((.9, 1.7), (.55, .40, .34), -6), ((-1.3, .25), (.32, .28, .22), 35)]
    for k, ((x, y), s, rz) in enumerate(parcels):
        carton("Parcel", (x - s[0] / 2, y - s[1] / 2, .06), (x + s[0] / 2, y + s[1] / 2, .06 + s[2]), rz, open_flaps=k == 2)
    carton("Parcel", (-1.35, 1.48, .44), (-1.03, 1.72, .62), 15, col=False)
    carton("Parcel", (.6, -2.2, hz0), (.95, -1.98, hz0 + .17), -8, col=False)
    # back: downpipe and a vent
    for sx in (-1, 1):
        cyl("Downpipe", .045, H + .12, (sx * (hw - .3), hd + .045, (H + .12) / 2), "graphite", "Z", 10)
        box("Downpipe_Clip", (sx * (hw - .3) - .06, hd, 1.2), (sx * (hw - .3) + .06, hd + .1, 1.24), "graphite", .002)
    box("Vent", (-.3, hd, 2.2), (.3, hd + .03, 2.5), "graphite", .004)


# ============================================================================================== furniture
def build_kitchen_island():
    """Island unit with a stone worktop: drawer stacks and doors on the -Y front, four doors on the +Y back, a
    recessed plinth and cream end panels. Decor (closed); kitchen_base / kitchen_drawer are the lootable units."""
    addmat("stone", "Worktop", "concrete", "concrete_smooth", (.86, .85, .82), rough=.4)
    addmat("unit", "IslandSage", "wood_thin", "fibercement_panel", (.33, .41, .30), rough=.62)
    W, D, H = 2.4, .9, .92
    hw, hd = W / 2, D / 2
    pt, top = .018, .04
    box("Plinth", (-hw + .06, -hd + .06, 0), (hw - .06, hd - .06, .10), "dark", .004, col="wood_thin")
    box("Core", (-hw + pt, -hd + pt, .10), (hw - pt, hd - pt, H - top), "lining", .002)
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - pt)))
        box("End_Panel", (xa, -hd, 0), (xb, hd, H - top), "cream", .004)
    box("Worktop", (-hw - .04, -hd - .05, H - top), (hw + .04, hd + .05, H), "stone", .008)
    colbox("Island_Body", (-hw, -hd, 0), (hw, hd, H), "wood_thin")
    z0, z1, g = .105, H - top - .004, .004

    def drawers(x0, x1, y, sgn):
        hs = [.20, .25, z1 - z0 - .45]
        z = z0
        for k, hz in enumerate(hs):
            ya, yb = sorted((y, y + sgn * pt))
            box("Drawer_Front", (x0 + g, ya, z + g), (x1 - g, yb, z + hz - g), "unit", .004)
            BL.pull(R, ((x0 + x1) / 2, y + sgn * pt if sgn < 0 else y + sgn * pt, z + hz - .07), min(.20, (x1 - x0) * .4))
            z += hz

    def doors(x0, x1, y, sgn, n):
        wd = (x1 - x0) / n
        for k in range(n):
            a, b = x0 + k * wd, x0 + (k + 1) * wd
            ya, yb = sorted((y, y + sgn * pt))
            box("Door", (a + g, ya, z0 + g), (b - g, yb, z1 - g), "unit", .004)
            hx = b - .05 if k % 2 == 0 else a + .05
            if sgn < 0:
                BL.pull(R, (hx, y - pt, z1 - .16), .15, vertical=True)
            else:
                pull_back(hx, y + pt, z1 - .16)
    # front (-Y): drawers | two doors | drawers
    yf = -hd + pt
    drawers(-hw + pt, -hw + pt + .6, yf, -1)
    doors(-hw + pt + .6, hw - pt - .6, yf, -1, 2)
    drawers(hw - pt - .6, hw - pt, yf, -1)
    # back (+Y): four doors
    doors(-hw + pt, hw - pt, hd - pt, 1, 4)
    # left on the worktop: a mug, a fruit bowl gone dusty, an open carton
    cyl("Mug", .04, .10, (0, 0, 0), "sage", "Z", 12, .004, mtx=at((.72, .05, H + .04), 35, 90, 0))
    cyl("Bowl", .08, .07, (-.2, .05, H + .035), "clay", "Z", 16, .01, r2=.14)
    obox("Chopping_Board", (.42, .28, .025), at((-.75, -.05, H + .0125), -12), "wood", .006)
    cyl("Bottle", .035, .26, (0, 0, 0), "glass", "Z", 12, .004, mtx=at((-.62, .22, H + .035), 70, 90, 0))


def pull_back(x, y, z, length=.15):
    """A vertical bar pull on a +Y facing panel."""
    box("Handle", (x - .009, y + .013, z - length / 2), (x + .009, y + .031, z + length / 2), "steel", .005)
    for dz in (-length * .36, length * .36):
        box("Handle_Post", (x - .006, y, z + dz - .006), (x + .006, y + .022, z + dz + .006), "steel", .002)


def build_workbench():
    """Garage workbench: a timber top on a graphite steel frame with a lower shelf, a pegboard back with tools, a
    bench vice on the front-left corner, a toolbox and cartons on the shelf."""
    addmat("peg", "Pegboard", "wood_thin", "fibercement_panel", (.62, .52, .38), rough=.8)
    addmat("bench_top", "BenchTop", "wood_thick", "wood_boards_stained", (1, .95, .9))
    W, D, H = 2.4, .72, .93
    hw, hd = W / 2, D / 2
    s = .05
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * (hw - .06), sy * (hd - .06)
            top = 1.95 if sy > 0 else H - .05
            box("Leg", (x - s / 2, y - s / 2, 0), (x + s / 2, y + s / 2, top), "graphite", .004, col="sheet_metal")
            box("Foot", (x - .045, y - .045, 0), (x + .045, y + .045, .012), "graphite", .003)
    for z in (H - .13, .20):
        for sy in (-1, 1):
            y = sy * (hd - .06)
            box("Rail", (-hw + .06 + s / 2, y - .02, z - .04), (hw - .06 - s / 2, y + .02, z + .04), "graphite", .004)
        for sx in (-1, 1):
            x = sx * (hw - .06)
            box("Rail", (x - .02, -hd + .06 + s / 2, z - .04), (x + .02, hd - .06 - s / 2, z + .04), "graphite", .004)
    box("Top", (-hw, -hd, H - .05), (hw, hd, H), "bench_top", .006, col="wood_thick")
    box("Shelf", (-hw + .085, -hd + .04, .24), (hw - .085, hd - .04, .26), "wood", .004, col="wood_thin")
    # pegboard on the back legs
    py = hd - .06
    box("Pegboard", (-hw + .03, py - .045, H + .02), (hw - .03, py - .025, 1.90), "peg", .004, col="wood_thin")
    box("Peg_Header", (-hw + .03, py - .055, 1.90), (hw - .03, py - .015, 1.95), "graphite", .004)
    for k in range(10):
        for j in range(5):
            x, z = -hw + .2 + k * .222, H + .2 + j * .18
            box("Peg_Hole", (x - .006, py - .046, z - .006), (x + .006, py - .045, z + .006), "lining", .0)
    pf = py - .045
    # tools on the pegboard (simple painted silhouettes with depth)
    box("Hammer_Handle", (-.95, pf - .03, 1.10), (-.92, pf, 1.42), "wood", .006)
    box("Hammer_Head", (-1.0, pf - .035, 1.42), (-.87, pf, 1.47), "steel", .006)
    for k, l in enumerate((.18, .22, .26, .30)):
        x = -.6 + k * .09
        box("Wrench", (x - .012, pf - .015, 1.55 - l), (x + .012, pf, 1.55), "steel", .004)
        box("Wrench_Jaw", (x - .025, pf - .015, 1.55), (x + .025, pf, 1.59), "steel", .004)
    prism("Saw_Blade", [(.0, 1.2), (.55, 1.32), (.55, 1.42), (.0, 1.42)], "Y", pf - .006, pf - .003, "steel", 0)
    box("Saw_Handle", (.55, pf - .025, 1.30), (.70, pf, 1.48), "clay", .02)
    for k in range(3):
        x = .9 + k * .08
        box("Screwdriver_Shaft", (x - .005, pf - .02, 1.30), (x + .005, pf - .01, 1.45), "steel", .002)
        box("Screwdriver_Grip", (x - .015, pf - .03, 1.45), (x + .015, pf, 1.56), ("sage", "clay", "cream")[k], .008)
    box("Shelf_Board", (-.3, pf - .16, 1.66), (.6, pf, 1.68), "wood", .003)
    cyl("Paint_Tin", .07, .15, (-.15, pf - .08, 1.755), "cream", "Z", 16, .004)
    cyl("Paint_Tin", .06, .12, (.05, pf - .08, 1.74), "sage", "Z", 16, .004)
    cyl("Jar", .045, .10, (.3, pf - .08, 1.73), "glass", "Z", 12, .003)
    # bench vice on the front-left corner
    vx = -hw + .25
    box("Vice_Base", (vx - .10, -hd + .02, H), (vx + .10, -hd + .20, H + .03), "redsteel", .006)
    box("Vice_Body", (vx - .07, -hd + .05, H + .03), (vx + .07, -hd + .19, H + .12), "redsteel", .01, col="metal_heavy")
    box("Vice_Jaw", (vx - .08, -hd + .005, H + .05), (vx + .08, -hd + .05, H + .15), "steel", .006)
    box("Vice_Jaw", (vx - .08, -hd + .07, H + .05), (vx + .08, -hd + .10, H + .15), "steel", .006)
    cyl("Vice_Screw", .012, .22, (vx, -hd - .06, H + .07), "steel", "Y", 10)
    cyl("Vice_Bar", .008, .18, (vx, -hd - .16, H + .07), "steel", "X", 8)
    colbox("Vice_Screw", (vx - .09, -hd - .17, H + .055), (vx + .09, -hd + .005, H + .085), "sheet_metal")
    # on the top: an open parts tray, a coffee can, a rag; on the shelf: toolbox and cartons
    box("Tray", (.2, -.2, H), (.6, .05, H + .05), "olive", .006)
    cyl("Coffee_Can", .06, .14, (.85, -.1, H + .07), "clay", "Z", 14, .004)
    obox("Rag", (.26, .2, .02), at((-.4, -.05, H + .01), 23), "cloth_sand", .008)
    box("Toolbox", (-.95, -.15, .26), (-.45, .1, .50), "redsteel", .012, col="sheet_metal")
    box("Toolbox_Handle", (-.78, -.035, .50), (-.62, -.015, .55), "dark", .006)
    carton("Carton", (.1, -.2, .26), (.6, .2, .58), -5)
    carton("Carton", (.7, -.15, .26), (1.05, .15, .46), 7, open_flaps=True)


def build_chest_of_drawers():
    """A tall chest of four drawers (lootable like the dresser): carcass on feet, a timber top, graduated drawers that
    hang on the carcass sides, each OPEN_DRAWER_n out 3-5 cm with LOOT_SLOT_n inside, two knobs per drawer."""
    w, d, h = .90, .48, 1.16
    thick, bottom = .025, .08
    hs = h - bottom - thick
    mat = "sage"
    box("Carcass_L", (-w / 2, -d / 2, bottom), (-w / 2 + thick, d / 2, bottom + hs), mat, .008, col=True)
    box("Carcass_R", (w / 2 - thick, -d / 2, bottom), (w / 2, d / 2, bottom + hs), mat, .008, col=True)
    box("Carcass_Base", (-w / 2 + thick, -d / 2, bottom), (w / 2 - thick, d / 2, bottom + thick), "liner", .008, col=True)
    box("Carcass_Top", (-w / 2 - .015, -d / 2 - .012, h - thick), (w / 2 + .015, d / 2 + .01, h), "wood", .008, col=True)
    hb = hs - thick
    box("Carcass_Back", (-w / 2 + thick, d / 2 - thick, bottom + thick), (w / 2 - thick, d / 2, bottom + thick + hb),
        "liner", .008, col=True)
    for x in (-w / 2 + .06, w / 2 - .06):
        for y in (-d / 2 + .06, d / 2 - .06):
            cyl("Foot", .022, bottom, (x, y, bottom / 2), "post", "Z", 12, .004, r2=.028)
    box("Plinth_Rail", (-w / 2 + .005, -d / 2 + .02, bottom - .03), (w / 2 - .005, -d / 2 + .04, bottom), "post", .004)
    ft = .022
    yb = -d / 2 - .001
    iw = w - 2 * thick - .002
    depth = d - thick - .03
    yc = yb + depth / 2
    heights = [.20, .22, .24, .27]          # top to bottom
    gap = .004
    avail = h - bottom - .04
    scale = (avail - gap * len(heights)) / sum(heights)
    heights = [x * scale for x in heights]
    ajars = [.035, .045, .03, .04]
    z = h - thick - .01
    for n, zh in enumerate(heights):
        ztop = z
        z0 = ztop - zh
        z = z0 - gap
        dr = BL.add("Drawer_Front", (w - .02, ft, zh), (0, yb - ft / 2, z0 + zh / 2), mat, R)
        dr = BL.movable(dr, str(n), "OPEN_DRAWER", (0, 0, 0), R, axis="-Y", ajar=ajars[n], travel=depth * .8)
        hz = zh * .72
        zbot = max(z0 + .022, bottom + thick + .0065) if n == len(heights) - 1 else z0 + .022
        BL.add("Drawer_Bottom", (iw - .03, depth, .012), (0, yc, zbot), "liner", dr, .003)
        for sx in (-1, 1):
            BL.add("Drawer_Side", (.015, depth, hz), (sx * (iw / 2 - .0075), yc, z0 + .016 + hz / 2), "liner", dr, .003)
        BL.add("Drawer_Back", (iw - .03, .015, hz), (0, yb + depth - .0075, z0 + .016 + hz / 2), "liner", dr, .003)
        for sx in (-1, 1):
            k = C.bc.cylinder("Knob", .018, .028, loc=(sx * w * .25, yb - ft - .014, z0 + zh * .55), rot=(90, 0, 0),
                              verts=12, mat=BL.M["steel"], bevel=.006, segments=1, smooth=40)
            C.apply(k)
            k.parent = dr
        BL.slot(dr, (0, yc, z0 + .05), n)


def build_garage_shelving():
    """Boltless steel shelving, three 1.2 m bays and five levels, stocked with cartons, storage tubs and paint tins;
    one carton has slid off and lies open on the floor."""
    addmat("tub", "StorageTub", "plastic", None, (.30, .36, .40), rough=.5)
    addmat("tub_lid", "TubLid", "plastic", None, (.62, .24, .12), rough=.5)
    addmat("deck", "ShelfDeck", "wood_thin", "timber_pallets", (1, .95, .85))
    bay, D, H = 1.2, .50, 2.0
    nb = 3
    W = nb * bay
    xs = [-W / 2 + k * bay for k in range(nb + 1)]
    s = .04
    for x in xs:
        for sy in (-1, 1):
            y = sy * (D / 2 - s / 2)
            box("Upright", (x - s / 2, y - s / 2, 0), (x + s / 2, y + s / 2, H), "graphite", .003, col="sheet_metal")
            box("Upright_Foot", (x - .03, y - .03, 0), (x + .03, y + .03, .008), "graphite", .002)
    levels = [.12, .55, .98, 1.41, 1.86]
    for z in levels:
        for a, b in zip(xs, xs[1:]):
            for sy in (-1, 1):
                y = sy * (D / 2 - s / 2)
                yi = sy * (D / 2 - s)            # the beam's inner face is the upright's inner face
                box("Beam", (a + s / 2, yi, z - .045), (b - s / 2, yi + sy * .024, z), "graphite", .0)
            # just under the beam tops (no lip to leave a slit beside the stock)
            xa, xb = a + s / 2, b - s / 2
            box("Deck", (xa, -D / 2 + s, z - .019), (xb, D / 2 - s, z - .0015), "deck", .0)
        colbox("Shelf", (xs[0] - s / 2, -D / 2, z - .045), (xs[-1] + s / 2, D / 2, z), "sheet_metal")
    # end bracing
    for x in (xs[0], xs[-1]):
        for (za, zb) in ((.12, .98), (.98, 1.86)):
            C.bar("Brace", (x, -D / 2 + .05, za), (x, D / 2 - .05, zb), .018, BL.M["graphite"], R)
    rng = random.Random(7)
    for li, z in enumerate(levels):
        clear = (levels[li + 1] - z - .07) if li + 1 < len(levels) else .40
        for bi, (a, b) in enumerate(zip(xs, xs[1:])):
            x, end = a + s / 2 + .04, b - s / 2 - .03
            while end - x > .17:
                if (li, bi) == (1, 2) and x > b - .6:
                    break                                   # the gap the fallen carton left
                kind = rng.random()
                if kind < .55 or end - x < .36:
                    bw = min(end - x, rng.uniform(.25, .45))
                    bh = min(clear, rng.uniform(.18, .34))
                    bd = rng.uniform(.30, .38)
                    carton("Carton", (x, -bd / 2, z), (x + bw, bd / 2, z + bh), rng.uniform(-2, 2),
                           open_flaps=rng.random() < .15)
                    x += bw + rng.uniform(.03, .08)
                elif kind < .8 and end - x >= .42:
                    bw, bd, bh = .40, .32, min(clear, .26)
                    box("Tub", (x + .01, -bd / 2, z), (x + bw - .01, bd / 2, z + bh - .02), "tub", .02, col="plastic")
                    box("Tub_Lid", (x, -bd / 2 - .01, z + bh - .025), (x + bw, bd / 2 + .01, z + bh), "tub_lid", .008)
                    x += bw + .05
                else:
                    x0, r = x, .085
                    hh = min(clear - .01, .19)
                    for k in range(rng.randint(2, 3)):
                        if x + 2 * r > end:
                            break
                        cyl("Paint_Tin", r, hh, (x + r, rng.uniform(-.03, .03), z + hh / 2),
                            rng.choice(("cream", "sage", "clay")), "Z", 12)
                        x += 2 * r + .03
                    if x > x0:
                        colbox("Tins", (x0, -.11, z), (x - .03, .11, z + hh), "sheet_metal")
                    x += .04
    # the carton that slid off: one corner on the floor, lying open in front of the unit
    carton("Fallen_Carton", (.75, -.62, 0), (1.15, -.30, .28), 24, open_flaps=True)
    carton("Fallen_Carton", (1.12, -.58, .0), (1.38, -.40, .14), -35)


def build_model_table():
    """Sales-office site-model table: a cream top on a graphite frame and six legs, a raised architectural model of
    the estate (lawn board, roads, rows of tiny show homes, trees and a toy crane); two houses knocked over."""
    addmat("lawn", "ModelLawn", "plastic", None, (.20, .30, .13), rough=.8)
    addmat("road", "ModelRoad", "plastic", None, (.30, .30, .31), rough=.7)
    addmat("model_white", "ModelWhite", "plastic", None, (.80, .79, .74), rough=.6)
    addmat("model_roof", "ModelRoof", "plastic", None, (.13, .13, .14), rough=.6)
    addmat("tree", "ModelTree", "plastic", None, (.18, .34, .14), rough=.8)
    W, D, H = 3.4, 1.7, .80
    hw, hd = W / 2, D / 2
    box("Top", (-hw, -hd, H - .04), (hw, hd, H), "cream", .008, col="wood_thick")
    box("Skirt", (-hw + .04, -hd + .04, H - .16), (hw - .04, hd - .04, H - .04), "graphite", .006, col="wood_thick")
    for x in (-hw + .1, 0, hw - .1):
        for sy in (-1, 1):
            box("Leg", (x - .03, sy * (hd - .1) - .03, 0), (x + .03, sy * (hd - .1) + .03, H - .16), "graphite", .004,
                col="sheet_metal")
    # the model: base board, plinth edge, roads, plots
    bx0, bx1, by0, by1 = -hw + .12, hw - .12, -hd + .12, hd - .12
    box("Model_Plinth", (bx0, by0, H), (bx1, by1, H + .06), "model_white", .006)
    box("Model_Lawn", (bx0 + .02, by0 + .02, H + .06), (bx1 - .02, by1 - .02, H + .075), "lawn", .003)
    box("Model_Road", (bx0 + .02, -.09, H + .075), (bx1 - .02, .09, H + .079), "road", .001)
    box("Model_Road", (-.09, by0 + .02, H + .075), (.09, -.09, H + .079), "road", .001)
    colbox("Model", (bx0, by0, H), (bx1, by1, H + .22), "plastic")
    rng = random.Random(4)
    houses = []
    for row, y in ((-1, -.38), (1, .38)):
        for k in range(6):
            x = bx0 + .25 + k * .5
            if abs(x) < .2 and row < 0:
                continue
            houses.append((x, y, row))
    for i, (x, y, row) in enumerate(houses):
        hw2, hd2, hh = .13, .11, rng.choice((.10, .13))
        fallen = i in (3, 8)
        if fallen:
            # knocked over onto its back edge, leaning on the lawn
            ang = 28 if i == 3 else -24
            ey = hd2 if ang > 0 else -hd2
            m = Matrix.Translation((x, y + ey, H + .079)) @ Matrix.Rotation(math.radians(ang), 4, "X") @ \
                Matrix.Translation((0, -ey, hh / 2))
        else:
            m = at((x, y, H + .079 + hh / 2), 0)
        obox("House", (2 * hw2, 2 * hd2, hh), m, rng.choice(("model_white", "model_white", "sage", "clay")), .004)
        roof_m = m @ Matrix.Translation((0, 0, hh / 2))
        pts = [(-hw2 - .01, 0), (hw2 + .01, 0), (0, .07)]
        prism("House_Roof", pts, "Y", -hd2 - .01, hd2 + .01, "model_roof", 0, mtx=roof_m)
        ya, yb = (y + hd2, -.09) if row < 0 else (.09, y - hd2)
        box("Drive", (x - .035, ya, H + .075), (x + .035, yb, H + .078), "road", .0)
    for k in range(10):
        x = rng.uniform(bx0 + .1, bx1 - .1)
        y = rng.choice((-1, 1)) * rng.uniform(.6, .66)
        cyl("Tree_Stem", .008, .06, (x, y, H + .105), "post", "Z", 6)
        cyl("Tree_Crown", .04, .09, (x, y, H + .17), "tree", "Z", 8, r2=.005)
    # toy tower crane in the middle of the model
    cx, cy = .15, -.18
    box("Crane_Mast", (cx - .015, cy - .015, H + .079), (cx + .015, cy + .015, H + .55), "yellow", .002)
    colbox("Crane", (cx - .25, cy - .02, H + .22), (cx + .55, cy + .02, H + .57), "plastic")
    box("Crane_Jib", (cx - .25, cy - .008, H + .55), (cx + .55, cy + .008, H + .57), "yellow", .002)
    box("Crane_Counterweight", (cx - .25, cy - .02, H + .52), (cx - .17, cy + .02, H + .55), "graphite", .002)
    # a blank label frame on the front edge
    box("Label_Frame", (-.3, -hd + .028, H - .12), (.3, -hd + .04, H - .04), "steel", .003)
    box("Label", (-.27, -hd + .026, H - .11), (.27, -hd + .028, H - .05), "cream", .0)


def build_armchair_boxed():
    """A box-arm armchair (the 'boxed' variant next to the rolled-arm armchair): square upholstered arms, a thick
    seat cushion, a tilted back cushion, low dark legs, faded terracotta fabric and a throw over one arm."""
    BL.M["fab"] = BL.tex_material("ChairFabric", "fabric", "fabric_soft.png", (.50, .21, .11), .86, .8)
    BL.M["fab_dark"] = BL.tex_material("ChairFabricDark", "fabric", "fabric_soft.png", (.33, .14, .08), .88, .8)
    BL.M["throw"] = BL.tex_material("ChairThrow", "fabric", "fabric_soft.png", (.55, .50, .40), .9, .6)
    W, D, H = .96, .88, .80
    hw, hd = W / 2, D / 2
    arm, leg, zb, back = .17, .09, .40, .19
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * (hw - .07), sy * (hd - .07)
            cyl("Leg", .018, leg + .01, (x, y, (leg + .01) / 2), "post", "Z", 10, .004, r2=.025)
    box("Base", (-hw + .04, -hd + .01, leg), (hw - .04, hd - .01, zb - .02), "fab_dark", .03)
    for sx in (-1, 1):
        xa, xb = sorted((sx * hw, sx * (hw - arm)))
        box("Arm", (xa, -hd, leg + .005), (xb, hd, .66), "fab", .05)
    box("Back", (-hw + arm - .01, hd - back, leg + .005), (hw - arm + .01, hd, H), "fab", .05)
    box("Seat_Cushion", (-hw + arm + .006, -hd + .01, zb - .02), (hw - arm - .006, hd - back - .01, zb + .15), "fab", .05)
    c = obox("Back_Cushion", (W - 2 * arm - .02, .16, .34), at((0, hd - back - .075, zb + .15 + .17), 0, -9), "fab", .05)
    obox("Pillow", (.32, .12, .30), at((-.12, hd - back - .2, zb + .15 + .15), 16, -14), "fab_dark", .05)
    # a throw folded over the right arm (a seated person's right = -X)
    ax = -(hw - arm / 2)
    obox("Throw_Top", (arm + .03, .46, .025), at((ax, -.05, .66 + .0125 + .004)), "throw", .01)
    obox("Throw_Side", (.025, .46, .32), at((-hw - .0125 - .002, -.05, .66 - .16 + .02), 0, 0, -3), "throw", .01)
    colbox("Chair_Seat", (-hw, -hd, 0), (hw, hd, zb + .15), "fabric")
    colbox("Chair_Back", (-hw + arm, hd - back, 0), (hw - arm, hd, H), "fabric")
    for sx in (-1, 1):
        colbox("Chair_Arm", (sx * hw, -hd, 0), (sx * (hw - arm), hd, .66), "fabric")


# ============================================================================================== utilities
def wheelie_bin(name, x, y, body, lid, lid_open=0.0, rz=0.0):
    """A 240 l wheelie bin, front (-Y) at its handle-free side: tapered body, overhanging lid hinged at the back,
    a handle bar and two wheels at the back."""
    w0, d0, w1, d1, hb = .50, .58, .58, .72, .98
    m = at((x, y, 0), rz)
    pts0 = [(-w0 / 2, -d0 / 2), (w0 / 2, -d0 / 2), (w0 / 2, d0 / 2 - .05), (-w0 / 2, d0 / 2 - .05)]
    pts1 = [(-w1 / 2, -d1 / 2 + .02), (w1 / 2, -d1 / 2 + .02), (w1 / 2, d1 / 2 - .03), (-w1 / 2, d1 / 2 - .03)]
    verts = [tuple(m @ Vector((u, v, .05))) for u, v in pts0] + [tuple(m @ Vector((u, v, hb))) for u, v in pts1]
    ob = C.mesh(name + "_Body", verts, BOX_FACES, BL.M[body], None)
    ob.parent = R
    finish_mesh(ob, .02)
    lm = m @ Matrix.Translation((0, d1 / 2 - .01, hb)) @ Matrix.Rotation(math.radians(-lid_open), 4, "X") @ \
        Matrix.Translation((0, -d1 / 2 - .005, .02))
    obox(name + "_Lid", (w1 + .03, d1 + .04, .04), lm, lid, .012)
    obox(name + "_Lid_Lip", (w1 - .02, .02, .06), lm @ Matrix.Translation((0, -d1 / 2 - .005, -.02)), lid, .006)
    obox(name + "_Handle", (w1 - .06, .04, .04), m @ Matrix.Translation((0, d1 / 2 - .015, hb - .05)), "graphite", .01)
    for sx in (-1, 1):
        cyl(name + "_Wheel", .10, .05, (0, 0, 0), "dark", "X", 14, .008, mtx=m @ Matrix.Translation((sx * (w0 / 2 - .02),
                                                                                                         d0 / 2 - .02, .10)))
    obox(name + "_Axle_Block", (w0 - .06, .08, .10), m @ Matrix.Translation((0, d0 / 2 - .07, .09)), body, .01)
    obox(name + "_Foot", (w0 - .12, .06, .052), m @ Matrix.Translation((0, -d0 / 2 + .05, .026)), body, .01)
    co = C.col_mesh(name, verts, BOX_FACES, "plastic")
    co.parent = R


def slat_panel(name, axis, a0, a1, c0, c1, z0, z1, mat="wood", slat=.09, gap=.03, col=True):
    """Horizontal slats spanning a0..a1 along `axis` ('X' or 'Y'), c0..c1 across it, from z0 up to z1."""
    z = z0
    while z + slat <= z1 + 1e-6:
        if axis == "X":
            box(name, (a0, c0, z), (a1, c1, z + slat), mat, .0)
        else:
            box(name, (c0, a0, z), (c1, a1, z + slat), mat, .0)
        z += slat + gap
    if col:
        lo = (a0, c0, z0) if axis == "X" else (c0, a0, z0)
        hi = (a1, c1, z1) if axis == "X" else (c1, a1, z1)
        colbox(name, lo, hi, "wood_thin")


def build_bin_store():
    """A slatted timber store for three wheelie bins: posts, slatted back, ends and dividers, three slatted front
    doors (one shut, one ajar, one hanging open) and three lids on the back rail (the middle one propped up)."""
    addmat("bin_sage", "BinSage", "plastic", None, (.20, .30, .18), rough=.55)
    addmat("bin_grey", "BinGrey", "plastic", None, (.08, .085, .09), rough=.55)
    addmat("bin_clay", "BinClayLid", "plastic", None, (.55, .20, .09), rough=.55)
    BL.M["slat"] = BL.M["darkwood"]
    W, D, H = 2.45, .92, 1.30
    hw, hd = W / 2, D / 2
    p = .07
    bays = 3
    bw = (W - p) / bays
    xs = [-hw + p / 2 + k * bw for k in range(bays + 1)]
    for x in xs:
        for sy in (-1, 1):
            y = sy * (hd - p / 2)
            box("Post", (x - p / 2, y - p / 2, 0), (x + p / 2, y + p / 2, H - .1), "darkpost", .006, col="wood_thick")
    # top rails front and back, a base rail
    for sy in (-1, 1):
        y = sy * (hd - p / 2)
        # 5 mm inside the post faces, so the rail and post faces do not share a plane
        box("Top_Rail", (-hw + .005, y - p / 2 + .005, H - .1), (hw - .005, y + p / 2 - .005, H - .04), "darkpost", .006,
            col="wood_thick")
    # slatted back, ends and dividers
    slat_panel("Back_Slat", "X", -hw + p, hw - p, hd - p / 2 - .01, hd - p / 2 + .01, .06, H - .12)
    for i, x in enumerate(xs):
        slat_panel("End_Slat", "Y", -hd + p, hd - p, x - .01, x + .01, .06, H - .12)
    # lids: six boards on two cleats, hinged on the top back corner of the back rail; the middle one propped open
    lid_angles = [0, 62, 0]
    ld = D - .01
    for i, (a, b) in enumerate(zip(xs, xs[1:])):
        x0, x1 = a + p / 2 + .004, b - p / 2 - .004
        ang = lid_angles[i]
        hinge = Vector(((x0 + x1) / 2, hd - .005, H - .04))
        m = Matrix.Translation(hinge) @ Matrix.Rotation(math.radians(-ang), 4, "X")
        for k in range(6):
            obox("Lid_Board", (x1 - x0, ld / 6 - .008, .022), m @ Matrix.Translation((0, -(k + .5) * ld / 6, .011)),
                 "slat", .0, "wood_thin")
        for xx in (-.25, .25):
            obox("Lid_Cleat", (.05, ld - .16, .03), m @ Matrix.Translation((xx * (x1 - x0), -ld / 2, -.015)), "darkpost",
                 .004)
            # hinge knuckle on the axis: it holds the rail corner and the lid's back edge
            cyl("Lid_Hinge_Knuckle", .009, .06, (0, 0, 0), "steel", "X", 8,
                mtx=Matrix.Translation(((x0 + x1) / 2 + xx * (x1 - x0), hd - .005, H - .04)))
        if ang:
            # a stay from the top of the back rail holds it up
            a_pt = Vector((x1 - .09, hd - p + .012, H - .04))
            b_pt = m @ Vector(((x1 - x0) / 2 - .09, -ld * .55, -.008))
            C.bar("Lid_Stay", tuple(a_pt), tuple(b_pt), .02, BL.M["steel"], R)
    # front doors: slatted leaves on strap hinges, hinged at their left (-X) edge on the post corner
    door_angles = [0, -24, -82]
    for i, (a, b) in enumerate(zip(xs, xs[1:])):
        x0, x1 = a + p / 2 + .004, b - p / 2 - .004
        ang = door_angles[i]
        yf = -hd + .005
        m = Matrix.Translation((x0, yf - .015, .05)) @ Matrix.Rotation(math.radians(ang), 4, "Z")
        dw, dh = x1 - x0, H - .17
        z = 0.0
        while z + .09 <= dh:
            obox("Door_Slat", (dw, .02, .09), m @ Matrix.Translation((dw / 2, 0, z + .045)), "slat", .0)
            z += .12
        for zz in (.12, dh - .12):
            obox("Door_Ledge", (dw - .004, .025, .07), m @ Matrix.Translation((dw / 2 - .004, .0225, zz)), "darkpost", .004)
            cyl("Door_Knuckle", .013, .07, (0, 0, 0), "steel", "Z", 10, mtx=Matrix.Translation((x0, yf - .015, .05 + zz)))
            obox("Door_Strap", (.16, .006, .04), m @ Matrix.Translation((.08, -.013, zz)), "steel", .0)
        obox("Door_Brace", (math.hypot(dw - .14, dh - .24), .02, .06),
             m @ Matrix.Translation((dw / 2, .0225, dh / 2)) @ Matrix.Rotation(math.atan2(dh - .24, dw - .14), 4, "Y"),
             "darkpost", .004)
        obox("Door_Pull", (.02, .03, .14), m @ Matrix.Translation((dw - .06, -.025, dh * .55)), "steel", .004)
        C.col_mesh("Door", box_corners((dw, .045, dh), m @ Matrix.Translation((dw / 2, .0075, dh / 2))), BOX_FACES,
                   "wood_thin").parent = R
    # the bins
    wheelie_bin("Bin_A", xs[0] + bw / 2, .02, "bin_grey", "bin_grey")
    wheelie_bin("Bin_B", xs[1] + bw / 2, .03, "bin_sage", "bin_sage", lid_open=0)
    wheelie_bin("Bin_C", xs[2] + bw / 2 + .03, -.08, "bin_grey", "bin_clay", rz=-6)
    # a split rubbish bag left in front of the open door
    ground(obox("Rubbish_Bag", (.42, .36, .30), at((xs[2] + bw / 2 + .2, -hd - .32, .172), 25, 6, 0), "dark", .12))


def build_rain_tank():
    """A round ribbed poly rainwater tank on a concrete pad: domed top with a screw lid and an inlet strainer, an
    outlet pipe with a tap and a hose stub, a sight gauge with a float on the front, a ladder of ribs."""
    addmat("tank", "TankSage", "plastic", "fibercement_panel", (.30, .38, .25), rough=.55)
    addmat("pipe", "PipeGrey", "plastic", None, (.20, .21, .22), rough=.5)
    Rr, Hh, pad = 1.15, 2.05, .10
    box("Pad", (-1.45, -1.45, 0), (1.45, 1.45, pad), "concrete", .02, col="concrete")
    prof = [(0, pad), (Rr - .05, pad), (Rr, pad + .05)]
    z = pad + .2
    while z < Hh - .15:
        prof += [(Rr, z - .05), (Rr + .035, z), (Rr + .035, z + .06), (Rr, z + .11)]
        z += .36
    prof += [(Rr, Hh), (Rr * .92, Hh + .10), (Rr * .62, Hh + .20), (.34, Hh + .24), (.34, Hh + .26), (0, Hh + .26)]
    lathe("Tank_Body", prof, "tank", 32)
    lathe("Tank_Lid", [(0, Hh + .26), (.345, Hh + .26), (.35, Hh + .285), (.31, Hh + .33), (0, Hh + .335)], "cream", 24)
    for k in range(8):
        a = 2 * math.pi * k / 8
        box("Lid_Grip", (.29 * math.cos(a) - .02, .29 * math.sin(a) - .02, Hh + .27), (.29 * math.cos(a) + .02,
                                                                                    .29 * math.sin(a) + .02, Hh + .32),
            "cream", .005)
    # inlet strainer and a downpipe stub at the back
    cyl("Inlet", .16, .12, (.45, .55, Hh + .22), "pipe", "Z", 16, .006)
    cyl("Inlet_Mesh", .13, .01, (.45, .55, Hh + .283), "graphite", "Z", 16)
    cyl("Downpipe_Stub", .05, .55, (.45, .55, Hh + .45), "pipe", "Z", 12)
    # outlet pipe, valve and tap at the front (-Y)
    cyl("Outlet", .045, .32, (0, -Rr - .12, .32), "pipe", "Y", 12, .004)
    box("Valve", (-.06, -Rr - .26, .26), (.06, -Rr - .16, .38), "pipe", .01)
    box("Valve_Handle", (-.10, -Rr - .23, .378), (.10, -Rr - .19, .408), "clay", .008)
    cyl("Tap", .03, .14, (0, -Rr - .33, .32), "steel", "Y", 10, .003)
    cyl("Tap_Spout", .022, .10, (0, -Rr - .38, .27), "steel", "Z", 10, .003)
    # sight gauge: a clear tube between two brackets, a clay float marking the level
    gx, gy = -.45, -math.sqrt(Rr ** 2 - .45 ** 2) - .09
    cyl("Gauge_Tube", .022, 1.5, (gx, gy, pad + .25 + .75), "glass", "Z", 10)
    for zz in (pad + .25, pad + 1.75):
        box("Gauge_Bracket", (gx - .04, gy - .03, zz - .025), (gx + .04, gy + .12, zz + .025), "cream", .006)
    cyl("Gauge_Float", .03, .07, (gx, gy, pad + .85), "clay", "Z", 10, .006)
    for k in range(6):
        box("Gauge_Tick", (gx + .018, gy - .005, pad + .4 + k * .25), (gx + .07, gy + .005, pad + .41 + k * .25), "graphite", .0)
    # overflow elbow on the side
    cyl("Overflow", .04, .25, (Rr + .1, 0, Hh - .1), "pipe", "X", 12)
    cyl("Overflow_Drop", .04, Hh - .1 - pad, (Rr + .2, 0, pad + (Hh - .1 - pad) / 2), "pipe", "Z", 12)
    ngon_prism_col("Tank", 0, 0, Rr + .035, pad, Hh, "plastic", 16)
    frustum_col("Tank_Dome", 0, 0, Rr, Hh, .36, Hh + .25, "plastic", 16)
    colbox("Tank_Lid", (-.3, -.3, Hh + .25), (.3, .3, Hh + .33), "plastic")
    colbox("Downpipe_Stub", (.40, .50, Hh + .16), (.50, .60, Hh + .72), "plastic")
    colbox("Outlet", (-.12, -Rr - .4, .2), (.12, -Rr + .02, .45), "plastic")


def build_shuttle_stop():
    """An open shuttle shelter: graphite steel posts and frames, a flat roof with a sage fascia, a glazed back wall
    (one pane broken out), a glazed -X end, a blank timetable panel at the +X end, a slatted bench, a litter bin."""
    addmat("fascia", "ShelterFascia", "sheet_metal", "fibercement_panel", (.30, .38, .27), rough=.55)
    addmat("paving", "StopPaving", "paving", "paving_slabs_moss")
    W, D, H = 4.0, 1.6, 2.55
    hw, hd = W / 2, D / 2
    box("Pad", (-hw - .1, -hd - .3, 0), (hw + .1, hd + .1, .08), "paving", .01, col="paving")
    zp = .08
    s = .08
    xs = (-hw + .05, -hw / 3, hw / 3, hw - .05)
    for x in xs:
        box("Post", (x - s / 2, hd - .1 - s / 2, zp), (x + s / 2, hd - .1 + s / 2, H), "graphite", .006, col="metal_heavy")
    for x in (xs[0], xs[-1]):
        box("Post", (x - s / 2, -hd + .15 - s / 2, zp), (x + s / 2, -hd + .15 + s / 2, H), "graphite", .006,
            col="metal_heavy")
    # roof: slab, sage fascia band, gutter rail
    box("Roof", (-hw - .15, -hd - .2, H), (hw + .15, hd + .05, H + .10), "graphite", .01, col="sheet_metal")
    box("Fascia", (-hw - .17, -hd - .22, H - .06), (hw + .17, -hd - .17, H + .14), "fascia", .006)
    for sx in (-1, 1):
        xa, xb = sorted((sx * (hw + .12), sx * (hw + .17)))
        box("Fascia", (xa, -hd - .17, H - .06), (xb, hd + .05, H + .14), "fascia", .006)
    box("Roof_Light", (-1.0, -.1, H - .02), (1.0, .05, H), "cream", .004)
    # back wall: three glazed bays in frames; the middle pane is broken out
    yb = hd - .1
    for i, (a, b) in enumerate(zip(xs, xs[1:])):
        x0, x1 = a + s / 2, b - s / 2
        for z in (zp + .12, H - .12):
            box("Frame_Rail", (x0, yb - .025, z - .03), (x1, yb + .025, z + .03), "graphite", .004, col="sheet_metal")
        if i == 1:
            # shards left in the frame
            prism("Glass_Shard", [(x0, zp + .15), (x0 + .35, zp + .15), (x0, zp + .62)], "Y", yb - .006, yb + .006, "glass")
            prism("Glass_Shard", [(x1 - .5, H - .15), (x1, H - .15), (x1, H - .55)], "Y", yb - .006, yb + .006, "glass")
            continue
        box("Glass", (x0, yb - .006, zp + .15), (x1, yb + .006, H - .15), "glass", .001, col="glass")
    # -X end glazed, +X end timetable panel
    xe = xs[0]
    for z in (zp + .12, H - .12):
        box("Frame_Rail", (xe - .025, -hd + .15 + s / 2, z - .03), (xe + .025, yb - s / 2, z + .03), "graphite", .004)
    box("End_Glass", (xe - .006, -hd + .15 + s / 2, zp + .15), (xe + .006, yb - s / 2, H - .15), "glass", .001, col="glass")
    xt = xs[-1]
    box("Timetable_Frame", (xt - .03, -hd + .15 + s / 2, .85), (xt + .03, yb - s / 2, 2.05), "graphite", .006,
        col="sheet_metal")
    box("Timetable_Panel", (xt - .035, -.40, .90), (xt - .03, .40, 2.0), "cream", .0)
    box("Timetable_Panel", (xt + .03, -.40, .90), (xt + .035, .40, 2.0), "cream", .0)
    box("Timetable_Header", (xt - .036, -.40, 1.82), (xt - .035, .40, 2.0), "fascia", .0)
    # bench: three slats on two cantilever brackets off the back posts
    by = yb - s / 2
    for x in (xs[1], xs[2]):
        box("Bench_Bracket", (x - .03, by - .42, .40), (x + .03, by, .44), "graphite", .004)
        box("Bench_Leg", (x - .03, by - .36, zp), (x + .03, by - .30, .40), "graphite", .004)
    for k in range(3):
        y0 = by - .393 + k * .14
        box("Bench_Slat", (-1.6, y0, .44), (1.6, y0 + .11, .48), "wood", .006)
    colbox("Bench", (-1.6, by - .42, zp), (1.6, by, .48), "wood_thin")
    # litter bin on the front +X post
    xb = xs[-1]
    yb2 = -hd + .15 - s / 2 - .183
    cyl("Litter_Bin", .16, .55, (xb, yb2, .45), "fascia", "Z", 16, .01, r2=.18)
    cyl("Litter_Bin_Rim", .19, .04, (xb, yb2, .73), "graphite", "Z", 16, .006)
    box("Litter_Bin_Strap", (xb - .04, yb2 + .15, .55), (xb + .04, -hd + .15 - s / 2, .62), "graphite", .004)
    ngon_prism_col("Litter_Bin", xb, yb2, .19, .18, .75, "sheet_metal", 12)
    box("Litter_Bin_Post", (xb - .03, yb2 - .03, zp), (xb + .03, yb2 + .03, .18), "graphite", .004)
    # dropped leaflets and a crushed can on the pad
    obox("Leaflet", (.21, .15, .004), at((-.7, -.5, zp + .002), 17), "cream", .0)
    obox("Leaflet", (.21, .15, .004), at((.9, .1, zp + .002), -40), "cream", .0)
    cyl("Can", .033, .09, (0, 0, 0), "clay", "Z", 12, .003, mtx=at((.4, -.6, zp + .033), 60, 90, 0))


# ============================================================================================== driver
SPECS = {
    # id: (category, builder, container, size, legacy source)
    "parcel_hub": ("buildings", build_parcel_hub, None, None, "ParcelHub"),
    "shed_clay": ("buildings", lambda: build_shed("shed_clay"), None, None, "Shed_Clay"),
    "shed_sage": ("buildings", lambda: build_shed("shed_sage"), None, None, "Shed_Sage"),
    "kitchen_island": ("furniture", build_kitchen_island, None, None, "KitchenIsland"),
    "workbench": ("furniture", build_workbench, None, None, "Workbench"),
    "chest_of_drawers": ("containers", build_chest_of_drawers, "dresser", "medium", "Dresser"),
    "garage_shelving": ("furniture", build_garage_shelving, None, None, "Shelving"),
    "model_table": ("furniture", build_model_table, None, None, "ModelTable"),
    "armchair_boxed": ("furniture", build_armchair_boxed, None, None, "Armchair"),
    "bin_store": ("utilities", build_bin_store, None, None, "BinStore"),
    "rain_tank": ("utilities", build_rain_tank, None, None, "RainTank"),
    "shuttle_stop": ("utilities", build_shuttle_stop, None, None, "ShuttleStop"),
    "picket_fence_1m": ("fences", lambda: build_fence("picket_fence_1m"), None, None, "Fence_Picket_1m"),
    "picket_fence_2m": ("fences", lambda: build_fence("picket_fence_2m"), None, None, "Fence_Picket_2m"),
    "picket_run_5m": ("fences", lambda: build_fence("picket_run_5m"), None, None, "Fence_Run_N"),
    "picket_run_10m": ("fences", lambda: build_fence("picket_run_10m"), None, None, "Fence_Run_S"),
}


def merge_catalog(entries):
    """Replace the given ids in assets/props/catalog.json in place (keep every other entry and the order)."""
    p = ROOT / "assets/props/catalog.json"
    data = json.loads(p.read_text())
    byid = {e["id"]: e for e in entries}
    out, seen = [], set()
    for r in data["props"]:
        if r["id"] in byid:
            out.append(byid[r["id"]])
            seen.add(r["id"])
        else:
            out.append(r)
    out += [e for e in entries if e["id"] not in seen]
    data["props"] = out
    C.write(p, data)


def main():
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    only = set(argv[argv.index("--only") + 1].split(",")) if "--only" in argv else None
    done = []
    for pid, (cat, fn, container, size, legacy) in SPECS.items():
        if only and pid not in only:
            continue
        begin(pid, cat, container, size or "medium")
        fn()
        merge_static()
        source = ("original procedural, rebuilt 2026-10-11 (assets/props/rebuilds/build_rebuilds.py); replaces the "
                  "assets/maps/showhome procedural %s block" % legacy)
        entry = save(pid, cat, source, container)
        done.append(entry)
        print("REBUILT", pid, entry["triangles"], "tris", entry["collision_volumes"], "volumes",
              [round(v, 2) for v in entry["size_m"]], flush=True)
    merge_catalog(done)
    print("REBUILDS_DONE", len(done), flush=True)


if __name__ == "__main__":
    main()
