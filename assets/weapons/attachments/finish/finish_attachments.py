"""The stocks, muzzles, grips and tactical parts at the reworked guns' level (DIRECTION_LOG 84). Takes each part's
geometry as built (attachments/round5/*, attachments/tactical), adds nothing to its size, nodes, origins or sockets,
and gives it one atlas with baked wear, engravings and marks (gunlib). The result goes to the game's models; the files
in the attachments folders stay the plain geometry, so this can run again.

  python finish_sheets.py
  sh ../../gunlib/blender_run.sh finish_attachments.py [--part=supp_556,grip] [--no-pictures] [--dry]
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
WEAPONS = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path[:0] = [HERE, os.path.join(WEAPONS, "round5"), os.path.join(WEAPONS, "gunlib")]
import r5lib as R  # noqa: E402
from r5lib import bpy  # noqa: E402

import finish_sheets as F  # noqa: E402
import gunlib as G  # noqa: E402

ONLY = str(R.FLAG["--part"]).split(",") if "--part" in R.FLAG else None
DRY = bool(R.FLAG.get("--dry"))
KEEP = ("LightLens", "LightLED", "LaserEmitter", "IRWindow", "ShieldGlass")      # lit or see-through: as they were
RENAME = {"Bore": "Dark"}
SIZE = {"stock": 1024, "ugl": 1024, "shield": 1024, "bipod": 1024, "supp": 1024}
# finer steel edges on the small parts
FOLDER = {"supp": "muzzle", "comp": "muzzle", "choke": "muzzle", "stock": "stocks"}


def source(pid, kind):
    for d in (f"round5/{FOLDER.get(kind, 'tactical')}", "tactical"):
        p = os.path.join(HERE, "..", d, f"ATT_{pid}.glb")
        if os.path.exists(p):
            return p
    raise FileNotFoundError(pid)


def clean():
    for o in list(bpy.data.objects):
        bpy.data.objects.remove(o)
    for _ in range(3):
        bpy.ops.outliner.orphans_purge(do_recursive=True)


def finish(pid):
    kind = pid.split("_")[0]
    clean()
    bpy.ops.import_scene.gltf(filepath=source(pid, kind), merge_vertices=True)
    objs = list(bpy.context.scene.objects)
    kept = {}
    for m in list(bpy.data.materials):
        tail = m.name.split(".")[0].split("_")[-1]
        if tail in KEEP:
            kept[m] = m.name
            m.name = m.name + "_glow"                    # gunlib gives such faces their own material back
        elif tail in RENAME:
            m.name = f"M_ATT_{RENAME[tail]}"
    meshes = [o for o in objs if o.type == "MESH"]
    baked = [o for o in meshes if not all(m in kept for m in o.data.materials)]
    t = os.path.join(HERE, "textures", pid)
    box = F.BOX[pid]
    sheets = G.Sheets(left=t + "_left.png", right=t + "_right.png", box=box)
    size = SIZE.get(kind, 512)
    G.atlas(baked, size=size)
    G.bake(baked, f"ATT_{pid}", os.path.join(HERE, "_work"), size=size, sheets=sheets, bevel=0.0004, edge_m=0.0012)
    for m, name in kept.items():
        m.name = name
    if not DRY:
        out = os.path.join(R.GAME_MODELS, FOLDER.get(kind, "tactical"), f"ATT_{pid}.glb")
        G.export_glb(out, objs)
    if not R.FLAG.get("--no-pictures"):
        G.studio()
        c = [(min(v) + max(v)) / 2 for v in zip(*[o.matrix_world @ v.co for o in meshes for v in o.data.vertices])]
        r = max(box[1] - box[0], box[3] - box[2])
        G.shoot(os.path.join(HERE, "renders", f"{pid}.png"), (c[0] + r * 1.15, c[1] + r * 0.55, c[2] + r * 0.5), c, 45,
                (800, 500), 32)


os.makedirs(os.path.join(HERE, "renders"), exist_ok=True)
for part in F.BOX:
    if not ONLY or any(part.startswith(o) for o in ONLY):
        finish(part)
sys.stdout.flush()
os._exit(0)
