"""The link spike (DIRECTION_LOG: it replaces the throwing knife). Re-runnable.

  python spike_sheets.py
  sh ../gunlib/blender_run.sh build_spike.py [--no-export]

A robot's mind sits in its frame through the link; this is rammed in to cut it for a moment. A hardened four-sided
spike with hollow faces, brass contact rings where it meets the grip, a chipped ivory shell in two halves over a
graphite core with a thin mint light between them, and a steel end cap.

Outputs (this folder and game/assets/models/weapons/link_spike/), Blender axes, tip toward -Y:
  link_spike.glb         in the hand: origin = the grip point
  link_spike_flight.glb  in flight and stuck in something: origin = the balance point, SPIKE_SOCKET_Tip on the point
  link_spike_ground.glb  lying on its side, origin on the floor under its middle
"""
import json
import math
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5rework as W  # noqa: E402
from r5rework import G, L, R  # noqa: E402
from r5lib import Matrix, Vector, bc, bpy  # noqa: E402

GAME = os.path.join(R.GAME_MODELS, "link_spike")
T = os.path.join(HERE, "textures")
bc.reset_scene()
COL = bc.collection("SPIKE")
TIP_Y, NECK_Y, SHELL_Y0, SHELL_Y1, CAP_Y = -0.160, -0.046, -0.027, 0.052, 0.066
BAL = Vector((0.0, -0.030, 0.0))
_m = {}


def M(key):
    if key not in _m:
        m = bpy.data.materials.new(f"M_SPIKE_{key}")
        m.use_nodes = True
        if key == "Glow":
            p = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
            p.inputs["Base Color"].default_value = (0.05, 0.35, 0.24, 1)
            p.inputs["Emission Color"].default_value = (0.05, 1.0, 0.45, 1)
            p.inputs["Emission Strength"].default_value = 1.1
        _m[key] = m
    return _m[key]


def lathe(prof, y, mat, steps=32, bevel=0.0004):
    o = L.lathe_y("_l", prof, y, 1, steps=steps, mat=M(mat))
    L.finish(o, bevel=bevel, segs=1, uv=False)
    return o


def spike():
    """Four edges, hollow faces: an eight-point star section shrinking to the point, a shoulder at its root."""
    st = []
    for y, r in ((NECK_Y, 0.0085), (NECK_Y - 0.004, 0.0125), (NECK_Y - 0.010, 0.0135), (-0.080, 0.0104),
                 (-0.105, 0.0075), (-0.130, 0.0044), (-0.150, 0.0018), (TIP_Y, 0.0003)):
        hollow = 0.54 if y < NECK_Y - 0.006 else 0.70
        sec = []
        for k in range(8):
            a = math.pi / 4 * k + math.pi / 2
            rr = r if k % 2 == 0 else r * hollow
            sec.append((rr * math.cos(a), rr * math.sin(a)))
        st.append((y, sec))
    o = L.loft("_spike", st, "Y", col=COL, mat=M("Machined"))
    L.finish(o, bevel=0.00035, segs=1, uv=False)
    return o


def shell():
    """The ivory shell: rounded sections with a waist for the fingers, slit along the top and bottom."""
    st = []
    for y, hw, hh, r in ((SHELL_Y0, 0.0150, 0.0150, 0.0060), (SHELL_Y0 + 0.003, 0.0172, 0.0176, 0.0070),
                         (-0.016, 0.0172, 0.0176, 0.0070), (-0.006, 0.0152, 0.0156, 0.0070),
                         (0.014, 0.0144, 0.0148, 0.0070), (0.032, 0.0154, 0.0158, 0.0070),
                         (0.044, 0.0168, 0.0172, 0.0070), (SHELL_Y1 - 0.003, 0.0168, 0.0172, 0.0070),
                         (SHELL_Y1, 0.0148, 0.0150, 0.0060)):
        st.append((y, R.rrect(hw, hh, r, segs=3)))
    o = L.loft("_shell", st, "Y", col=COL, mat=M("Chipped"))
    cut = [R.S("_c", [(-0.0021, 0.0125), (0.0021, 0.0125), (0.0021, 0.03), (-0.0021, 0.03)], -0.10, 0.10, M("Dark")),
           R.S("_c", [(-0.0021, -0.03), (0.0021, -0.03), (0.0021, -0.0125), (-0.0021, -0.0125)], -0.10, 0.10, M("Dark"))]
    for sx in (1, -1):              # finger flats on both sides
        x = sorted((sx * 0.0131, sx * 0.03))
        cut.append(R.P("_c", [(-0.010, -0.0052), (-0.007, -0.0085), (0.033, -0.0085), (0.036, -0.0052), (0.036, 0.0015),
                              (0.033, 0.0045), (-0.007, 0.0045), (-0.010, 0.0015)], x[0], x[1], M("Dark")))
    L.boolean(o, cut)
    L.finish(o, bevel=0.0005, segs=1, uv=False)
    return o


def build():
    ex = [spike(), shell()]
    # the neck: a steel stem, brass contacts between dark insulators, a stepped collar
    ex.append(lathe([(0, 0), (0.0088, 0), (0.0088, 0.020), (0, 0.020)], NECK_Y - 0.001, "Dark"))
    for k in range(3):
        ex.append(lathe([(0.004, 0), (0.0104, 0), (0.0110, 0.0006), (0.0110, 0.0022), (0.0104, 0.0028), (0.004, 0.0028)],
                        NECK_Y + 0.0008 + 0.0043 * k, "BrassTrim"))
    ex.append(lathe([(0, 0), (0.0128, 0), (0.0142, 0.0014), (0.0142, 0.0052), (0.0132, 0.0060), (0, 0.0060)],
                    -0.0325, "Gunmetal"))
    # the core seen through the slits, with the light strip on top
    ex.append(lathe([(0, 0), (0.0132, 0), (0.0132, 0.078), (0, 0.078)], -0.0265, "Graphite"))
    g = R.S("_glow", [(-0.0011, 0.0120), (0.0011, 0.0120), (0.0011, 0.0148), (-0.0011, 0.0148)], -0.014, 0.040, M("Glow"))
    L.finish(g, bevel=0, uv=False)
    ex.append(g)
    for sx in (1, -1):
        # stippled rubber finger pads, set a hair under the shell, with grip ribs
        x = sorted((sx * 0.0100, sx * 0.0139))
        p = R.P("_pad", [(-0.0094, -0.0050), (-0.0066, -0.0079), (0.0326, -0.0079), (0.0354, -0.0050), (0.0354, 0.0013),
                         (0.0326, 0.0039), (-0.0066, 0.0039), (-0.0094, 0.0013)], x[0], x[1], M("Stipple"))
        L.finish(p, bevel=0.0004, segs=1, uv=False)
        ex.append(p)
        for k in range(7):
            y = -0.0045 + 0.0060 * k
            x = sorted((sx * 0.0110, sx * 0.0147))
            rib = R.P("_rib", [(y, -0.0066), (y + 0.0022, -0.0066), (y + 0.0022, 0.0026), (y, 0.0026)], x[0], x[1], M("Rubber"))
            L.finish(rib, bevel=0.0005, segs=1, uv=False)
            ex.append(rib)
        ex.append(W.screw(M("Gunmetal"), 0.0170, -0.0165, -0.0045, sx, 0.0020, 0.0012))
        ex.append(W.screw(M("Gunmetal"), 0.0164, 0.0445, -0.0045, sx, 0.0020, 0.0012))
        # the charge window: a dark bezel round a small mint pane, just behind the collar
        x = sorted((sx * 0.0145, sx * 0.0177))
        b = R.P("_bez", [(-0.0243, 0.0010), (-0.0222, 0.0010), (-0.0222, 0.0072), (-0.0243, 0.0072)], x[0], x[1], M("Dark"))
        L.finish(b, bevel=0.0003, segs=1, uv=False)
        ex.append(b)
    # the end cap: an orange seal, a knurled steel cap, a recessed dark end
    ex.append(lathe([(0, 0), (0.0150, 0), (0.0156, 0.0005), (0.0156, 0.0019), (0.0150, 0.0024), (0, 0.0024)],
                    SHELL_Y1 - 0.0004, "Signal"))
    cap = L.lathe_y("_cap", [(0, 0), (0.0146, 0), (0.0160, 0.0012), (0.0160, 0.0086), (0.0140, 0.0112), (0.0098, 0.0112),
                             (0.0090, 0.0092), (0, 0.0092)], SHELL_Y1 + 0.0018, 1, steps=40, mat=M("Gunmetal"))
    cuts = []
    for k in range(10):
        a = 2 * math.pi * k / 10
        cuts.append(R.cyl_y("_k", 0.0016, SHELL_Y1 + 0.0040, SHELL_Y1 + 0.02, 0.0166 * math.cos(a), 0.0166 * math.sin(a),
                            segs=8, mat=M("Dark")))
    L.boolean(cap, cuts)
    L.finish(cap, bevel=0.0004, segs=1, uv=False)
    ex.append(cap)
    return ex


def joined(objs, name):
    for o in objs:
        if o.modifiers:
            bc.apply_modifiers(o)
    G.select(objs)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    o = bpy.context.object
    o.name = o.data.name = name
    return o


def export(key, mesh, sockets):
    root = L.empty(f"SPIKE_{key}", (0, 0, 0), COL, 0.03, "ARROWS")
    R.parent(mesh, root)
    socks = []
    for n, at in sockets.items():
        e = R.empty(n, at, COL)
        R.parent(e, root)
        socks.append(e)
    name = "link_spike" if key == "Root" else f"link_spike_{key}"
    path = os.path.join(HERE, name + ".glb")
    G.export_glb(path, [root, mesh] + socks)
    os.makedirs(GAME, exist_ok=True)
    shutil.copyfile(path, os.path.join(GAME, name + ".glb"))


def copy_of(o, name, xf):
    c = o.copy()
    c.data = o.data.copy()
    c.name = c.data.name = name
    COL.objects.link(c)
    c.parent = None
    c.data.transform(xf)
    return c


def main():
    parts = build()
    for o in parts:
        if o.modifiers:
            bc.apply_modifiers(o)
    G.atlas(parts, size=2048)
    G.bake(parts, "link_spike", os.path.join(HERE, "_work"), size=2048,
           sheets=G.Sheets(left=f"{T}/sheet_left.png", right=f"{T}/sheet_right.png", box=(-0.17, 0.08, -0.03, 0.03)))
    o = joined(parts, "SPIKE_Body")
    L.apply_xform(o)
    print("[spike] triangles", R.tri_count([o]), flush=True)
    G.studio()
    for n, eye, at, fov in (("left", (0.24, -0.26, 0.13), (0, -0.045, 0), 38), ("top", (-0.16, 0.05, 0.27), (0, -0.045, 0), 38)):
        G.shoot(os.path.join(HERE, "renders", f"spike_{n}.png"), eye, at, fov, (1600, 900), 48)
    if R.FLAG.get("--no-export"):
        return
    fl = copy_of(o, "SPIKE_flight_Body", Matrix.Translation(-BAL))
    mid = Matrix.Translation(Vector((0, -(TIP_Y + CAP_Y) / 2, 0)))
    gr = copy_of(o, "SPIKE_ground_Body", Matrix.Rotation(math.radians(17), 4, "Z") @ Matrix.Rotation(math.radians(80), 4, "Y") @ mid)
    zmin = min(v.co.z for v in gr.data.vertices)
    gr.data.transform(Matrix.Translation((0, 0, -zmin)))
    export("Root", o, {"SPIKE_SOCKET_Hand": (0, 0, 0), "SPIKE_SOCKET_Tip": (0, TIP_Y, 0)})
    export("flight", fl, {"SPIKE_SOCKET_FlightTip": (0, TIP_Y - BAL.y, 0)})
    export("ground", gr, {})
    with open(os.path.join(HERE, "tri_counts.json"), "w") as f:
        json.dump({"held": R.tri_count([o])}, f)


main()
