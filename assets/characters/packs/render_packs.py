"""Pictures of the packs on the frames.

    blender -b --factory-startup --python-exit-code 1 -P assets/characters/packs/render_packs.py -- [--quick] [frame:pack ...]

Opens each frame's .blend (A1: its draft, `build_robot.py -- a1 --draft`) with the pack plugged in;
writes `art/briefs/player_robots/models/packs.jpg` (`--quick`: the work folder).
"""
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "robots")]
import bpy  # noqa: E402
from mathutils import Matrix, Vector  # noqa: E402

import robot_lib as R  # noqa: E402

ARGV = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
QUICK = "--quick" in ARGV
PAIRS = [a.split(":") for a in ARGV if ":" in a] or [("a1", "field"), ("r6", "module_m"), ("c3", "module_l")]
WORK = Path(os.environ.get("VALETF_ROBOT_WORK") or (HERE / "_work"))
SOCKET = Vector((0.0, 0.115, 1.285))
os.environ["VALETF_RENDER_CPU"] = "1"
rows = {"back34": [], "side34": [], "close": []}
for frame, pack in PAIRS:
    bpy.ops.wm.open_mainfile(filepath=str(WORK / "a1/a1_draft.blend" if frame == "a1" else HERE.parent / f"robots/{frame}/{frame}.blend"), load_ui=False)
    P = frame.upper()
    for o in bpy.data.objects:
        if o.type == "MESH":
            o.hide_render = o.name != f"{P}_LOD0"
    src = WORK / f"pack_{pack}/{pack}_quick.blend" if QUICK else HERE / f"{pack}.blend"
    with bpy.data.libraries.load(str(src)) as (a, b):
        b.objects = [f"{pack}_LOD0"]
    ob = b.objects[0]
    bpy.context.scene.collection.objects.link(ob)
    ob.matrix_world = Matrix.Translation(SOCKET)
    ob.hide_render = False
    R.studio()
    R.a_pose(bpy.data.objects[f"{P}_Rig"])
    s, smp = (0.5, 12) if QUICK else (1.0, 64)
    for v, d, c, h in (("back34", (0.62, 1, 0.16), (0, 0, 1.12), 1.30), ("side34", (1, 0.12, 0.10), (0, 0.06, 1.24), 0.95), ("close", (-0.5, 1, 0.30), (0, 0.15, 1.23), 0.62)):
        rows[v].append(R.shoot(WORK / f"packs_{frame}_{v}.png", d, Vector(c), h, res=(int(900 * s), int(900 * s)), lens=85, samples=smp))
R.sheet([p for r in rows.values() for p in r], (WORK if QUICK else R.RENDERS) / "packs.jpg", cols=len(PAIRS))
