"""Throwing knife (id knife_throw, prefix KNIFE; design/systems/ROUND5_GUNS.md "Sidearms"). Re-runnable.

Run:
  "C:/Program Files/Blender Foundation/Blender 5.2/blender.exe" -b --factory-startup --python-exit-code 1 \
      -P build_knife.py -- [--no-export] [--render]
Outputs (this folder): knife.blend, knife_throw.glb/.fbx (held: origin = the hand's grip point, blade toward -Y,
edges up/down, flats facing +-X), knife_throw_flight.glb (in flight: origin = the balance point, plus an optional
translucent spin-blur disc), knife_throw_ground.glb (lying flat on its side for pick-up, origin on the ground under
its centre), sockets.json, poses.json, tri_counts.json; game copies in game/assets/models/weapons/knife/.

Design (original): a slim, balanced one-piece blade, about 23 cm. A leaf-shaped double-edged spear point with a
diamond section, a coated graphite flat with bright machined edge bevels, a sand cord wrap on the skeleton tang and
a lanyard ring at the pommel. No real product's outline.
"""
import json
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5lib as R  # noqa: E402
from r5lib import L, bc, bpy, Vector, Matrix  # noqa: E402

OUT = HERE
TEXOUT = os.path.join(OUT, "textures")
bc.reset_scene()
COL = {k: bc.collection(k) for k in ("KNIFE_Held", "KNIFE_Flight", "KNIFE_Ground")}
M = R.Mats("KNIFE", TEXOUT)
TIP_Y, GUARD_Y, POMMEL_Y = -0.168, -0.044, 0.064


def log(*a):
    print("[knife]", *a, flush=True)


def blade():
    """Lofted diamond-section blade: hexagon sections (spine point, edge bevel shoulders) scaled per station."""
    stations = []
    n = 14
    for k in range(n + 1):
        t = k / n
        y = GUARD_Y + (TIP_Y - GUARD_Y) * t
        # leaf: widest at 40 %, then a long taper to the point
        h = 0.0115 + 0.0035 * math.sin(math.pi * min(t / 0.8, 1.0)) if t < 0.62 else 0.0
        if t >= 0.62:
            u = (t - 0.62) / 0.38
            h = (0.0115 + 0.0035 * math.sin(math.pi * 0.62 / 0.8)) * (1 - u ** 1.35)
        h = max(h, 0.0004)
        tc = max(0.0021 * (h / 0.015) ** 0.6, 0.00035)
        e = min(0.0038, h * 0.45)
        sec = [(0.0, h), (tc, h - e), (tc, -(h - e)), (0.0, -h), (-tc, -(h - e)), (-tc, h - e)]
        stations.append((y, sec))
    b = L.loft("KNIFE_Blade", stations, "Y", col=COL["KNIFE_Held"], mat=M("graphite"))
    b.data.materials.append(M("machined"))
    for p in b.data.polygons:
        if abs(p.normal.x) < 0.93:
            p.material_index = 1
    R.flat(b, 25)
    return b


def tang():
    side = [(GUARD_Y + 0.004, 0.0105), (POMMEL_Y - 0.010, 0.0100), (POMMEL_Y, 0.0060), (POMMEL_Y, -0.0060),
            (POMMEL_Y - 0.010, -0.0100), (GUARD_Y + 0.004, -0.0105), (GUARD_Y - 0.002, -0.0090),
            (GUARD_Y - 0.002, 0.0090)]
    t = R.P("KNIFE_Tang", side, -0.0018, 0.0018, M("gunmetal"), COL["KNIFE_Held"])
    L.boolean(t, R.cyl_x("_ring", 0.0042, -0.01, 0.01, cy=POMMEL_Y - 0.008, cz=0.0, segs=16, mat=M("dark")))
    R.finish(t, bevel=0.0005, segs=1, angle=35)
    # cord wrap: rounded section with ring grooves
    wrap = R.S("KNIFE_Wrap", R.rrect(0.0052, 0.0112, 0.004, segs=3), -0.036, 0.040, M("sand"), COL["KNIFE_Held"])
    cuts = []
    for k in range(13):
        yy = -0.032 + k * 0.0058
        cuts.append(R.ring_y("_g", 0.03, 0.0102, yy - 0.0007, yy + 0.0007, segs=16, mat=M("sand_stipple")))
    L.boolean(wrap, cuts)
    R.finish(wrap, bevel=0.0010, segs=1, angle=35)
    return t, wrap


def main():
    root = L.empty("KNIFE_Root", (0, 0, 0), COL["KNIFE_Held"], 0.03, "ARROWS")
    b = blade()
    t, w = tang()
    held = [b, t, w]
    for o in held:
        R.parent(o, root)
    R.finalize(M.reps)
    # balance point: volume-weighted centroid (steel parts only, the wrap is light)
    tot, acc = 0.0, Vector((0, 0, 0))
    for o in (b, t):
        me = o.data
        me.calc_loop_triangles()
        for tri in me.loop_triangles:
            a, c, d = (o.matrix_world @ me.vertices[i].co for i in tri.vertices)
            v = a.dot(c.cross(d)) / 6.0
            tot += v
            acc += v * (a + c + d) / 4.0
    bal = acc / tot if abs(tot) > 1e-12 else Vector((0, -0.04, 0))
    bal = Vector((0.0, round(bal.y, 4), 0.0))
    sockets = {"KNIFE_SOCKET_Hand": (0, 0, 0), "KNIFE_SOCKET_Tip": (0, TIP_Y, 0), "KNIFE_SOCKET_Balance": tuple(bal)}
    socks = []
    for nm, loc in sockets.items():
        e = R.empty(nm, loc, COL["KNIFE_Held"])
        R.parent(e, root)
        socks.append(e)
    R.write_sockets(os.path.join(OUT, "sockets.json"), sockets)
    root["pose_note"] = "view-space poses for the held, aimed-throw and melee states are in poses.json"
    # view-space poses (weapon_models.ron hip convention: pos metres, yaw / pitch / roll degrees, of the grip point)
    poses = {
        "convention": "weapon_models.ron hip pose: the knife's origin (grip) at pos in view space (+X right, +Y up, "
                      "-Z ahead), turned yaw (Y), pitch (X), roll (Z) after the model is turned to face ahead",
        "held": {"pos": [0.17, -0.19, -0.30], "yaw": 8.0, "pitch": 28.0, "roll": -12.0,
                 "note": "idle in the right hand, blade forward and tipped up"},
        "throw_windup": {"pos": [0.22, -0.06, -0.20], "yaw": 4.0, "pitch": 70.0, "roll": -20.0,
                         "note": "raised beside the head before the release"},
        "melee_start": {"pos": [0.26, -0.10, -0.26], "yaw": 35.0, "pitch": 10.0, "roll": -75.0,
                        "note": "slash wind-up, out to the right, edge leading"},
        "melee_end": {"pos": [-0.12, -0.22, -0.34], "yaw": -40.0, "pitch": -5.0, "roll": -85.0,
                      "note": "slash follow-through, low left"},
        "flight": {"spin_axis_gltf": [1.0, 0.0, 0.0], "spin_rps": 2.5,
                   "note": "knife_throw_flight.glb spins about its origin (the balance point) end over end"},
    }
    with open(os.path.join(OUT, "poses.json"), "w") as f:
        json.dump(poses, f, indent=2)
    stats = {"held": R.tri_count(held)}
    bad = R.mesh_report(held)
    log("TRIS", stats, "balance", tuple(bal), "issues", bad or "none")
    if R.FLAG.get("--render"):
        import r5render as RR
        RR.studio(24)
        rd = os.path.join(OUT, "_work", "iter")
        for v in ("right", "three_quarter", "top"):
            RR.shoot(held, os.path.join(rd, f"knife_{v}.png"), v, res=(900, 500))
    if R.FLAG.get("--no-export"):
        return
    R.export_set(os.path.join(OUT, "knife_throw"), [root] + held + socks)
    R.copy_to_game(os.path.join(OUT, "knife_throw.glb"), "knife")
    R.save_blend(os.path.join(OUT, "knife.blend"), TEXOUT)
    # ---- in flight: lighter copy, origin at the balance point, + optional spin-blur disc
    froot = L.empty("KNIFE_flight", (0, 0, 0), COL["KNIFE_Flight"], 0.03, "ARROWS")
    fl = []
    for o in held:
        c = o.copy()
        c.data = o.data.copy()
        c.name = o.name.replace("KNIFE_", "KNIFE_flight_")
        COL["KNIFE_Flight"].objects.link(c)
        c.parent = None
        c.matrix_world = o.matrix_world.copy()
        L.apply_xform(c)
        L.move(c, -bal)
        fl.append(c)
    fl = R.make_lod1(fl, ratio=0.5, min_diag=0.0)
    rmax = max((v.co.length for o in fl for v in o.data.vertices), default=0.13)
    blur_m = L.gl_material("M_KNIFE_SpinBlur", (0.30, 0.31, 0.33), rough=0.6)
    pr = next(n for n in blur_m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    pr.inputs["Alpha"].default_value = 0.16
    try:
        blur_m.surface_render_method = "BLENDED"
    except Exception:
        pass
    disc = R.cyl_x("KNIFE_flight_SpinBlur", rmax, -0.0004, 0.0004, segs=32, mat=blur_m, col=COL["KNIFE_Flight"])
    R.flat(disc)
    disc["note"] = "optional: show while spinning fast, alpha-blended, no glow"
    for o in fl + [disc]:
        R.parent(o, froot)
    froot["spin_axis_gltf"] = [1.0, 0.0, 0.0]
    froot["spin_rps"] = 2.5
    R.export_set(os.path.join(OUT, "knife_throw_flight"), [froot] + fl + [disc], fbx=False)
    R.copy_to_game(os.path.join(OUT, "knife_throw_flight.glb"), "knife")
    stats["flight"] = R.tri_count(fl + [disc])
    # ---- on the ground: lying on its flat, slight yaw, origin on the floor under its centre
    groot = L.empty("KNIFE_ground", (0, 0, 0), COL["KNIFE_Ground"], 0.03, "ARROWS")
    gl = []
    for o in held:
        c = o.copy()
        c.data = o.data.copy()
        c.name = o.name.replace("KNIFE_", "KNIFE_ground_")
        COL["KNIFE_Ground"].objects.link(c)
        c.parent = None
        c.matrix_world = o.matrix_world.copy()
        L.apply_xform(c)
        gl.append(c)
    mid = Vector((0.0, (TIP_Y + POMMEL_Y) / 2, 0.0))
    rot = Matrix.Rotation(math.radians(17.0), 4, "Z") @ Matrix.Rotation(math.radians(90.0), 4, "Y")
    for c in gl:
        c.data.transform(Matrix.Translation(-mid))
        c.data.transform(rot)
    zmin = min(v.co.z for c in gl for v in c.data.vertices)
    for c in gl:
        c.data.transform(Matrix.Translation((0, 0, -zmin)))
        R.parent(c, groot)
    pk = R.empty("KNIFE_ground_SOCKET_Pickup", (0, 0, 0.01), COL["KNIFE_Ground"])
    R.parent(pk, groot)
    groot["pickup_radius_m"] = 0.9
    R.export_set(os.path.join(OUT, "knife_throw_ground"), [groot] + gl + [pk], fbx=False)
    R.copy_to_game(os.path.join(OUT, "knife_throw_ground.glb"), "knife")
    stats["ground"] = R.tri_count(gl)
    with open(os.path.join(OUT, "tri_counts.json"), "w") as f:
        json.dump(stats, f, indent=2)
    log("TRIS final", stats)
    if bad:
        raise SystemExit(1)


main()
