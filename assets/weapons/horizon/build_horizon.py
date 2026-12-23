"""HORIZON: builds horizon_shape.py and bakes its finish (round5/r5rework.py, gunlib).

  sh ../gunlib/blender_run.sh build_horizon.py [--clay] [--dry] [--no-pictures]
horizon_sheets.py (system Python) draws the panel lines first.
--clay: flat colours, no bake and no export: a quick look at the shape."""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "round5"))
import r5rework as W  # noqa: E402
from r5rework import G, R, bpy  # noqa: E402

G.RECIPES["Shell"] = dict(G.RECIPES["White"], base=(0.60, 0.59, 0.57), rough=0.42, wear=0.30, bare=((0.30, 0.30, 0.30), 0.2, 0.45),
                          fine=4e-6, grime=0.45)
G.RECIPES["Frame"] = dict(G.RECIPES["Charcoal"], base=(0.034, 0.035, 0.039), wear=0.45, rough=0.50)
G.RECIPES["Orb"] = dict(G.RECIPES["Dark"], base=(0.004, 0.004, 0.005), metal=0.0, rough=0.07, wear=0.0, fine=0.0)
T = os.path.join(HERE, "textures")
SHEET = G.Sheets(left=os.path.join(T, "sheet_left.png"), right=os.path.join(T, "sheet_right.png"), box=(-0.31, 0.07, -0.13, 0.17))


def sheets(key):
    return SHEET if key.endswith("_base") else None


C = (0, -0.100, 0.022)
SHOTS = [("horizon_right", (-0.95, C[1], C[2]), C, 34), ("horizon_left", (0.95, C[1], C[2]), C, 34),
         ("horizon_front", (-0.48, -0.66, 0.17), C, 36), ("horizon_back", (-0.42, 0.50, 0.20), C, 38)]
if "--clay" in R.ARGS:
    src = open(os.path.join(HERE, "horizon_shape.py"), encoding="utf-8").read()
    ns = {"__name__": "gun", "__file__": os.path.join(HERE, "horizon_shape.py")}
    R.export_set = lambda p, objs, fbx=True: p + ".glb"
    R.export_part = lambda p, o, fbx=True: p + ".glb"
    R.copy_to_game = lambda a, b: a

    def look(path, tex):
        for m in bpy.data.materials:
            if m.name.endswith("_Orb") and m.use_nodes:
                next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Roughness"].default_value = 0.07
        for o in bpy.data.objects:
            if o.type == "MESH" and o.modifiers:
                G.select([o])
        W.join_details(W.details([o for o in bpy.data.objects if o.type == "MESH"]))
        print("[horizon] triangles", R.tri_count([o for o in bpy.data.objects if o.type == "MESH"]), flush=True)
        G.studio()
        for name, eye, at, fov in SHOTS:
            G.shoot(f"C:/vetf-target/guns/shots/clay_{name}.png", eye, at, fov, (1344, 768), 24)
        sys.stdout.flush()
        os._exit(0)
    R.save_blend = look
    exec(compile(src, "horizon_shape.py", "exec"), ns)
else:
    R.GAME_MODELS = os.path.join(HERE, "_work")      # not in the game yet: Alex cleared the model, not the gun
    os.makedirs(os.path.join(R.GAME_MODELS, "horizon"), exist_ok=True)
    W.run(os.path.join(HERE, "horizon_shape.py"), sheets, lambda ns: None, SHOTS)
